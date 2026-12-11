//! The map of each site's callsites, over maps of the tests' own, so no test shares state with
//! another through the global map or `tracing`'s registry.

use core::cell::Cell;
use core::ptr;
use core::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Barrier;

use cgp::core::log_extra::LogSite;
use cgp_log_tracing::{
    AddressMap, CommonKeys, NO_COMMON_KEYS, SiteCallsites, SiteKey, callsite_in, entry_in,
};
use tracing_core::{Callsite, Level};

// Property: the postcondition of entry_in, over a map of its own: each address's value is made
// once, and later calls return it without running `make`.
#[test]
fn entry_in_makes_each_address_once() {
    let map: AddressMap<usize, u32> = Default::default();
    let made = Cell::new(0);
    let make = |value| {
        made.set(made.get() + 1);
        value
    };
    assert_eq!(entry_in(&map, 8, || make(1)), 1);
    assert_eq!(
        entry_in(&map, 8, || make(2)),
        1,
        "a second call keeps the first value"
    );
    assert_eq!(
        entry_in(&map, 16, || make(3)),
        3,
        "another address gets its own value"
    );
    assert_eq!(made.get(), 2, "make runs once per address");
}

// Concern: two threads asking for one address at once could each run `make` and see different
//   values.
// Handled: entry_in runs `make` only under the write lock, inside `or_insert_with`, so the thread
//   that loses the race finds the winner's value.
// Property: the postcondition of entry_in, for threads that race on one address. The barrier
//   starts eight threads together, which samples the schedules rather than covering them all.
#[test]
fn entry_in_gives_racing_threads_one_value() {
    const THREADS: usize = 8;
    let map: AddressMap<usize, usize> = Default::default();
    let made = AtomicUsize::new(0);
    let barrier = Barrier::new(THREADS);
    let values: Vec<usize> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..THREADS)
            .map(|thread| {
                let (map, made, barrier) = (&map, &made, &barrier);
                scope.spawn(move || {
                    barrier.wait();
                    entry_in(map, 8, || {
                        made.fetch_add(1, Ordering::SeqCst);
                        thread
                    })
                })
            })
            .collect();
        handles
            .into_iter()
            .map(|handle| handle.join().unwrap())
            .collect()
    });
    assert_eq!(made.load(Ordering::SeqCst), 1, "make runs once");
    assert!(
        values.iter().all(|&value| value == values[0]),
        "one value: {values:?}"
    );
}

// Property: the postconditions of callsite_in on identity and registration: one site and level
// give one callsite, registered once; each level and each site get their own, even for two sites
// with equal contents.
#[test]
fn callsite_in_registers_one_callsite_per_site_and_level() {
    static SITE_A: LogSite = LogSite::new("test::a", "test", "a.rs", 1);
    static SITE_B: LogSite = LogSite::new("test::a", "test", "a.rs", 1);
    const KEYS: &[&str] = &["k"];
    let map: AddressMap<SiteKey, &'static SiteCallsites> = Default::default();
    let registered = Cell::new(0);
    let callsite = |site, level| {
        callsite_in(&map, site, level, NO_COMMON_KEYS, KEYS, |_| {
            registered.set(registered.get() + 1)
        })
    };
    let a = callsite(&SITE_A, Level::INFO);
    assert!(
        ptr::eq(a, callsite(&SITE_A, Level::INFO)),
        "one site and level give one callsite"
    );
    assert!(
        !ptr::eq(a, callsite(&SITE_A, Level::WARN)),
        "each level has its own callsite"
    );
    assert!(
        !ptr::eq(a, callsite(&SITE_B, Level::INFO)),
        "equal sites give two callsites"
    );
    assert_eq!(registered.get(), 3, "each site and level registers once");
}

// Property: callsite_in's postcondition on the metadata: the fields are "message" and then the
// keys, and the target, file, line, module path, and level are the site's and the call's.
#[test]
fn callsite_in_builds_metadata_from_the_site_and_keys() {
    static SITE: LogSite = LogSite::new("test::target", "test::module", "m.rs", 12);
    let map: AddressMap<SiteKey, &'static SiteCallsites> = Default::default();
    let meta = callsite_in(&map, &SITE, Level::WARN, NO_COMMON_KEYS, &["k"], |_| {}).metadata();
    let names: Vec<_> = meta.fields().iter().map(|field| field.name()).collect();
    assert_eq!(names, ["message", "k"], "the message, then the keys");
    assert_eq!(
        (
            meta.target(),
            meta.file(),
            meta.line(),
            meta.module_path(),
            *meta.level()
        ),
        (
            "test::target",
            Some("m.rs"),
            Some(12),
            Some("test::module"),
            Level::WARN
        ),
        "the site's location and the call's level",
    );
}

// Property: callsite_in's postcondition for common keys: one site called with two sets of common
// keys, as two contexts sharing a generic function do, gets one callsite per set, each naming the
// message, then its common keys, then the call's keys.
#[test]
fn callsite_in_gives_each_set_of_common_keys_its_own_callsite() {
    static SITE: LogSite = LogSite::new("test::shared", "test", "s.rs", 1);
    const REQUEST: CommonKeys = CommonKeys::new(&["request_id"]);
    let map: AddressMap<SiteKey, &'static SiteCallsites> = Default::default();
    let registered = Cell::new(0);
    let names = |common| {
        let callsite = callsite_in(&map, &SITE, Level::INFO, common, &["k"], |_| {
            registered.set(registered.get() + 1)
        });
        let names: Vec<_> = callsite
            .metadata()
            .fields()
            .iter()
            .map(|field| field.name())
            .collect();
        names
    };
    assert_eq!(names(NO_COMMON_KEYS), ["message", "k"]);
    assert_eq!(names(REQUEST), ["message", "request_id", "k"]);
    assert_eq!(
        names(NO_COMMON_KEYS),
        ["message", "k"],
        "the first set keeps its callsite"
    );
    assert_eq!(
        registered.get(),
        2,
        "one registration per set of common keys"
    );
}

// Concern: a caller that reuses one site with another key set would record its values under the
// first call's names.
// Handled: callsite_in's debug assertion compares the callsite's names with each call's keys.
// Property: in a debug build, a second key set at one site with the same common keys panics.
#[test]
#[cfg(debug_assertions)]
#[should_panic(expected = "one log site called with two key sets")]
fn callsite_in_rejects_a_second_key_set_at_one_site_in_debug_builds() {
    static SITE: LogSite = LogSite::new("test::reused", "test", "r.rs", 1);
    let map: AddressMap<SiteKey, &'static SiteCallsites> = Default::default();
    callsite_in(&map, &SITE, Level::INFO, NO_COMMON_KEYS, &["a"], |_| {});
    callsite_in(&map, &SITE, Level::INFO, NO_COMMON_KEYS, &["b"], |_| {});
}

// Property: the postcondition of CommonKeys::new: the identity follows the keys' content,
// whatever their address, and tells apart lists that join to the same text, reordered lists, and
// lists with an added empty key.
#[test]
fn common_keys_identity_follows_content() {
    static STATIC_KEYS: [&str; 2] = ["a", "b"];
    let leaked: &'static [&'static str] = Box::leak(Box::new(["a", "b"]));
    assert_eq!(
        CommonKeys::new(&STATIC_KEYS).id,
        CommonKeys::new(leaked).id,
        "equal content"
    );
    for other in [&["ab"][..], &["a"], &["b", "a"], &["a", "b", ""], &[]] {
        assert_ne!(
            CommonKeys::new(&STATIC_KEYS).id,
            CommonKeys::new(other).id,
            "{other:?}"
        );
    }
}
