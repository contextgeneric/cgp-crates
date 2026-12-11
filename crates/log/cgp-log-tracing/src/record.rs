//! The filter's decision and the dispatch of a recorded event through a site's callsite.

use core::fmt::{Arguments, Debug, Display};

use cgp::core::log_extra::{LogEvent, LogPrimitive, LogSite, LogValue};
use tracing_core::field::{self, DebugValue, DisplayValue, Value};
use tracing_core::{Event, Level, LevelFilter, Metadata, dispatcher};

use crate::{CommonKeys, callsite_for, wants_call};

/// A field value in the shape `tracing` records it, so [`as_value`](Recorded::as_value) can
/// borrow it as a `&dyn Value`.
enum Recorded<'a> {
    Str(&'a str),
    I64(i64),
    U64(u64),
    I128(i128),
    U128(u128),
    F64(f64),
    Bool(bool),
    Error(&'a (dyn std::error::Error + 'static)),
    Debug(DebugValue<&'a dyn Debug>),
    Display(DisplayValue<&'a dyn Display>),
}

impl<'a> Recorded<'a> {
    /// `value` in the shape `tracing` records it, or `None` for an absent value, whose field the
    /// callsite still names but whose slot stays empty, so a subscriber's visitor never sees it.
    ///
    /// The `Display` and `Any` values, and any kind `cgp-log-extra` adds later, lack a typed path
    /// in `tracing`, so they are recorded through the value's own `Display`, which `LogValue`
    /// requires. For a `Display` value that output is the wrapped value's, and for an `Any` value
    /// it is the type's own.
    fn new(value: &'a dyn LogValue) -> Option<Self> {
        Some(match value.log_value() {
            LogPrimitive::Str(value) => Self::Str(value),
            LogPrimitive::I64(value) => Self::I64(value),
            LogPrimitive::U64(value) => Self::U64(value),
            LogPrimitive::I128(value) => Self::I128(value),
            LogPrimitive::U128(value) => Self::U128(value),
            LogPrimitive::F64(value) => Self::F64(value),
            LogPrimitive::Bool(value) => Self::Bool(value),
            LogPrimitive::Error(value) => Self::Error(value),
            LogPrimitive::Debug(value) => Self::Debug(field::debug(value)),
            LogPrimitive::Absent => return None,
            _ => Self::Display(field::display(value as &dyn Display)),
        })
    }

    fn as_value(&self) -> &dyn Value {
        match self {
            Self::Str(value) => value,
            Self::I64(value) => value,
            Self::U64(value) => value,
            Self::I128(value) => value,
            Self::U128(value) => value,
            Self::F64(value) => value,
            Self::Bool(value) => value,
            Self::Error(value) => value,
            Self::Debug(value) => value,
            Self::Display(value) => value,
        }
    }
}

/// The values of one event's fields after the message: the common fields, which a call without a
/// receiver leaves empty, then the call's own.
///
/// When `common` is neither empty nor `common_len` long, as a `HasCommonLogFields` provider that
/// breaks its postcondition would make it, [`get`](Fields::get) gives `None` for each missing
/// common value and ignores extra ones; a debug build's `record` reports it.
#[derive(Clone, Copy)]
pub struct Fields<'v> {
    /// The number of common keys, which the callsite's field names hold whatever `common` holds.
    pub common_len: usize,
    /// The common values, or none for a call without a receiver.
    pub common: &'v [&'v dyn LogValue],
    /// The call's own values.
    pub values: &'v [&'v dyn LogValue],
}

impl<'v> Fields<'v> {
    /// The number of fields after the message, as the callsite names them.
    pub fn len(&self) -> usize {
        self.common_len + self.values.len()
    }

    /// Whether the event has no field besides its message.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The value of field `i`, counted after the message, or `None` for an empty common field.
    pub fn get(&self, i: usize) -> Option<&'v dyn LogValue> {
        if i < self.common_len {
            self.common.get(i).copied()
        } else {
            self.values.get(i - self.common_len).copied()
        }
    }
}

/// The site's metadata at `level` when a call is wanted, building and registering the site's
/// callsite on its first call at that level.
///
/// Postcondition: `Some` exactly when `level` passes `tracing`'s static and global level filters
/// and the callsite's cached interest, or the current subscriber's `enabled` when that interest
/// is `Sometimes` or `Unset`, admits it; `enabled` is asked only in that case.
pub fn enabled_metadata(
    level: Level,
    site: &'static LogSite,
    common: CommonKeys,
    keys: &[&'static str],
) -> Option<&'static Metadata<'static>> {
    if level > tracing::level_filters::STATIC_MAX_LEVEL || level > LevelFilter::current() {
        return None;
    }
    let callsite = callsite_for(site, level, common, keys);
    let meta = callsite.meta().expect("callsite_for sets the metadata");
    wants_call(callsite.interest(), || {
        dispatcher::get_default(|current| current.enabled(meta))
    })
    .then_some(meta)
}

/// Records `event` at `level` through the site's callsite.
///
/// With `RECHECK`, it first repeats the level and interest checks that `tracing`'s macros make
/// before every dispatch, since `Event::dispatch` asks only the subscriber's `event_enabled`.
/// Either way it looks the site's callsite up, since the event dispatches through that
/// callsite's metadata.
///
/// Precondition: without `RECHECK`, the caller has asked `enabled_metadata` for this level and
/// site and got `Some`, as `LogToTracing`'s filter does; `common` is empty or holds one value per
/// key in `common_keys`, which a debug build checks.
pub fn record<const RECHECK: bool>(
    level: Level,
    common_keys: CommonKeys,
    common: &[&dyn LogValue],
    event: LogEvent<'_>,
) {
    let keys = event.fields.keys();
    let meta = if RECHECK {
        let Some(meta) = enabled_metadata(level, event.site, common_keys, keys) else {
            return;
        };
        meta
    } else {
        callsite_for(event.site, level, common_keys, keys)
            .meta()
            .expect("callsite_for sets the metadata")
    };
    debug_assert!(
        common.is_empty() || common.len() == common_keys.keys.len(),
        "the common values do not match the common keys"
    );
    let fields = Fields {
        common_len: common_keys.keys.len(),
        common,
        values: event.fields.values(),
    };
    dispatch(meta, &event.message, fields);
}

/// Records the field values, with the message first, on the stack for up to 16 fields and on
/// the heap beyond.
///
/// The stack buffers come in steps of 4, 8, and 16, because filling a fixed 31-slot buffer more
/// than doubled an accepted event's cost when measured, and stable Rust cannot size an array by
/// the field count.
fn dispatch(meta: &'static Metadata<'static>, message: &Arguments<'_>, fields: Fields<'_>) {
    match fields.len() {
        0..=4 => dispatch_with::<4, 5>(meta, message, fields),
        5..=8 => dispatch_with::<8, 9>(meta, message, fields),
        9..=16 => dispatch_with::<16, 17>(meta, message, fields),
        _ => dispatch_on_heap(meta, message, fields),
    }
}

/// Records the field values, with the message first, in buffers of `N` and `M` slots.
///
/// Precondition: `fields.len() <= N` and `M == N + 1`; `dispatch` picks `N` by the field count,
/// and a debug build checks both.
fn dispatch_with<const N: usize, const M: usize>(
    meta: &'static Metadata<'static>,
    message: &Arguments<'_>,
    fields: Fields<'_>,
) {
    debug_assert!(
        fields.len() <= N && M == N + 1,
        "more fields than the buffer holds"
    );
    let count = fields.len().min(N);
    let recorded: [Option<Recorded<'_>>; N] =
        core::array::from_fn(|i| fields.get(i).filter(|_| i < count).and_then(Recorded::new));

    let mut slots: [Option<&dyn Value>; M] = [None; M];
    slots[0] = Some(message);
    for i in 0..count {
        slots[i + 1] = recorded[i].as_ref().map(Recorded::as_value);
    }

    let value_set = meta.fields().value_set_all(&slots[..count + 1]);
    Event::dispatch(meta, &value_set);
}

/// Records the field values, with the message first, in vectors on the heap.
fn dispatch_on_heap(meta: &'static Metadata<'static>, message: &Arguments<'_>, fields: Fields<'_>) {
    let recorded: Vec<Option<Recorded<'_>>> = (0..fields.len())
        .map(|i| fields.get(i).and_then(Recorded::new))
        .collect();
    let slots: Vec<Option<&dyn Value>> = core::iter::once(Some(message as &dyn Value))
        .chain(
            recorded
                .iter()
                .map(|value| value.as_ref().map(Recorded::as_value)),
        )
        .collect();
    let value_set = meta.fields().value_set_all(&slots);
    Event::dispatch(meta, &value_set);
}
