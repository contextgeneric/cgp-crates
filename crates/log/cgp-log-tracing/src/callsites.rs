//! The `tracing` callsites of each log site, kept in a map keyed by the site's address and the
//! context's common keys, since the magic macro's `static LogSite` holds only constants.

use core::hash::{BuildHasherDefault, Hash, Hasher};
use core::sync::atomic::{AtomicU8, Ordering};
use std::collections::HashMap;
use std::sync::{LazyLock, OnceLock, PoisonError, RwLock};

use cgp::core::log_extra::LogSite;
use tracing_core::callsite::{self, Callsite, Identifier};
use tracing_core::field::FieldSet;
use tracing_core::metadata::Kind;
use tracing_core::subscriber::Interest;
use tracing_core::{Level, Metadata};

use crate::CachedInterest;

/// A `tracing` callsite for one level of one log site, which caches its interest as
/// `DefaultCallsite` does.
///
/// `DefaultCallsite::new` needs the metadata first, while the metadata's `FieldSet` names the
/// callsite, so the callsite holds its metadata in a `OnceLock` filled after it has an address.
///
/// Invariant: once `meta` is set, its `FieldSet` names this callsite, which `tracing` requires of
/// every value set built from it, and `interest` holds a code that `CachedInterest::code` gives.
/// The fields are private, so only `new_callsites`, `callsite_in`, and `set_interest` set them.
pub struct SiteCallsite {
    meta: OnceLock<Metadata<'static>>,
    interest: AtomicU8,
}

impl SiteCallsite {
    /// The callsite's cached interest, `Unset` until a registration stores one.
    pub fn interest(&self) -> CachedInterest {
        CachedInterest::from_code(self.interest.load(Ordering::Relaxed))
    }

    /// The callsite's metadata, or `None` before `callsite_in` sets it.
    pub fn meta(&'static self) -> Option<&'static Metadata<'static>> {
        self.meta.get()
    }
}

impl Callsite for SiteCallsite {
    fn set_interest(&self, interest: Interest) {
        let code = CachedInterest::from_interest(&interest).code();
        self.interest.store(code, Ordering::SeqCst);
    }

    fn metadata(&self) -> &Metadata<'_> {
        self.meta
            .get()
            .expect("callsite_in sets the metadata before it registers the callsite")
    }
}

/// A log site's callsites, one per level, built once per site and set of common keys, and
/// leaked. A site logged at a level chosen at runtime uses several; a site at a static level uses
/// one.
///
/// Invariant: `names[0] == "message"`, and the metadata of `by_level[i]`, once set, has the level
/// at index `i` and the field names `names`, so an event's first value is its message and each
/// level's events reach the callsite of that level. The fields are private, so only
/// `new_callsites` and `callsite_in` set them.
pub struct SiteCallsites {
    names: &'static [&'static str],
    name: &'static str,
    by_level: [SiteCallsite; 5],
}

/// A hasher for addresses and identities: one multiplication per word, since the backend's keys
/// are an address and an identity computed beforehand. A key that hashes bytes, which the
/// backend's keys never do, costs one multiplication per byte.
#[derive(Default)]
pub struct AddressHasher(u64);

impl Hasher for AddressHasher {
    fn write(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.write_u64(u64::from(byte));
        }
    }

    fn write_usize(&mut self, address: usize) {
        self.write_u64(address as u64);
    }

    fn write_u64(&mut self, word: u64) {
        self.0 = (self.0 ^ word).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    }

    fn finish(&self) -> u64 {
        self.0
    }
}

/// A map keyed by addresses, behind the lock that every thread logging through it shares.
pub type AddressMap<K, V> = RwLock<HashMap<K, V, BuildHasherDefault<AddressHasher>>>;

/// The key of a site's callsites: the site's address, unique to its `static`, and the identity
/// of the context's common keys, since contexts with different common keys share a site.
pub type SiteKey = (usize, u64);

/// A context's common keys with an identity computed from their content.
///
/// A constant's address is not unique, since each use of a constant may copy it, so the content,
/// not the address, tells sets of keys apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CommonKeys {
    /// The keys, in the order the values come.
    pub keys: &'static [&'static str],
    /// The identity of the keys' content.
    pub id: u64,
}

impl CommonKeys {
    /// The keys with their identity.
    ///
    /// Postcondition: equal key lists give equal `id`s; unequal ones give unequal `id`s except for
    /// FNV-1a's collisions, which `callsite_in`'s debug assertion reports.
    pub const fn new(keys: &'static [&'static str]) -> Self {
        // FNV-1a over each key's bytes, each key followed by 0xFF, which no UTF-8 text contains,
        // so lists that join to the same text, such as ["a", "b"] and ["ab"], differ.
        let mut id: u64 = 0xcbf2_9ce4_8422_2325;
        let mut k = 0;
        while k < keys.len() {
            let bytes = keys[k].as_bytes();
            let mut b = 0;
            while b < bytes.len() {
                id = (id ^ bytes[b] as u64).wrapping_mul(0x0100_0000_01b3);
                b += 1;
            }
            id = (id ^ 0xFF).wrapping_mul(0x0100_0000_01b3);
            k += 1;
        }
        Self { keys, id }
    }
}

/// The common keys of a context without common fields.
pub const NO_COMMON_KEYS: CommonKeys = CommonKeys::new(&[]);

/// Each log site's callsites, keyed by the site and the context's common keys.
static BY_ADDRESS: LazyLock<AddressMap<SiteKey, &'static SiteCallsites>> =
    LazyLock::new(Default::default);

/// The value `map` holds for `address`, made by `make` and inserted when it is absent.
///
/// Postcondition: every call with the same `map` and `address` returns the same value, and
/// `make` runs at most once per address, under the write lock; a call that finds the value under
/// the read lock does not run `make`.
pub fn entry_in<K: Copy + Eq + Hash, V: Copy>(
    map: &AddressMap<K, V>,
    address: K,
    make: impl FnOnce() -> V,
) -> V {
    // A thread that panicked while holding the lock leaves the map whole, since an insert is its
    // only write, so a poisoned lock is used as it is rather than failing every later call.
    let found = map
        .read()
        .unwrap_or_else(PoisonError::into_inner)
        .get(&address)
        .copied();
    match found {
        Some(value) => value,
        // A call that loses the race to insert uses the winner's entry.
        None => *map
            .write()
            .unwrap_or_else(PoisonError::into_inner)
            .entry(address)
            .or_insert_with(make),
    }
}

/// The callsites of the site at `file` and `line`, without metadata yet, whose field names are
/// `"message"`, then `common`, then `keys`.
pub fn new_callsites(
    file: &str,
    line: u32,
    common: &[&'static str],
    keys: &[&'static str],
) -> SiteCallsites {
    let mut names = vec!["message"];
    names.extend_from_slice(common);
    names.extend_from_slice(keys);
    SiteCallsites {
        names: Box::leak(names.into_boxed_slice()),
        name: Box::leak(format!("event {file}:{line}").into_boxed_str()),
        by_level: core::array::from_fn(|_| SiteCallsite {
            meta: OnceLock::new(),
            interest: AtomicU8::new(CachedInterest::Unset.code()),
        }),
    }
}

/// The index of `level` in a site's callsites, from TRACE at 0 to ERROR at 4.
fn level_index(level: Level) -> usize {
    if level == Level::TRACE {
        0
    } else if level == Level::DEBUG {
        1
    } else if level == Level::INFO {
        2
    } else if level == Level::WARN {
        3
    } else {
        4
    }
}

/// The site's callsite for `level`, built on the first call at that level and registered with
/// `tracing`.
///
/// Precondition: every call at `site` with the same `common` passes the same keys, as the magic
/// macro does; a debug build checks it.
/// Postcondition: every call with the same `site`, `common`, and `level` returns the same
/// callsite, calls with different sites or different `common` return different callsites, and
/// each callsite is registered with `tracing` once, by the call that stored its metadata.
pub fn callsite_for(
    site: &'static LogSite,
    level: Level,
    common: CommonKeys,
    keys: &[&'static str],
) -> &'static SiteCallsite {
    callsite_in(&BY_ADDRESS, site, level, common, keys, |callsite| {
        callsite::register(callsite)
    })
}

/// [`callsite_for`] over an explicit map, registering each callsite through `register`, so a test
/// passes its own map and counts the registrations without `tracing`'s global registry.
///
/// Precondition: every call at `site` with the same `common` passes the same keys; a debug build
/// checks it.
/// Postcondition: the postconditions of `callsite_for` for `map`, with one callsite per site,
/// `common`, and level, and `register` called once per callsite, by the call that stored the
/// metadata, whose fields are `"message"`, then `common`, then `keys`, and whose target, file,
/// line, and module path are the site's.
pub fn callsite_in(
    map: &AddressMap<SiteKey, &'static SiteCallsites>,
    site: &'static LogSite,
    level: Level,
    common: CommonKeys,
    keys: &[&'static str],
    register: impl FnOnce(&'static SiteCallsite),
) -> &'static SiteCallsite {
    let key = (site as *const LogSite as usize, common.id);
    let callsites: &'static SiteCallsites = entry_in(map, key, || {
        Box::leak(Box::new(new_callsites(
            site.file,
            site.line,
            common.keys,
            keys,
        )))
    });
    debug_assert!(
        callsites.names[1..]
            .iter()
            .eq(common.keys.iter().chain(keys)),
        "one log site called with two key sets"
    );

    let callsite = &callsites.by_level[level_index(level)];
    if callsite.meta.get().is_none() {
        let metadata = Metadata::new(
            callsites.name,
            site.target,
            level,
            Some(site.file),
            Some(site.line),
            Some(site.module_path),
            FieldSet::new(callsites.names, Identifier(callsite)),
            Kind::EVENT,
        );
        // Only the call that sets the metadata registers the callsite: `OnceLock::set` succeeds for
        // one caller, so threads racing on a new callsite register it once.
        if callsite.meta.set(metadata).is_ok() {
            register(callsite);
        }
    }
    callsite
}
