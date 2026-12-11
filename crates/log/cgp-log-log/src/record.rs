//! The filter's decision and the record that `log`'s global logger receives.

use core::fmt::Display;

use cgp::core::log_extra::{LogEvent, LogPrimitive, LogValue};
use log::kv::{self, Key, Source, VisitSource};
use log::{Level, Metadata, Record};

/// Whether a call at `level` with `target` is wanted.
///
/// Postcondition: `true` exactly when `level` passes `log`'s static and global maximum levels
/// and the global logger's `enabled` admits the call's metadata; `enabled` is asked only when
/// both levels pass.
pub fn enabled(level: Level, target: &str) -> bool {
    level <= log::STATIC_MAX_LEVEL
        && level <= log::max_level()
        && log::logger().enabled(&Metadata::builder().level(level).target(target).build())
}

/// Records `event` at `level` to the global logger, with `common_keys` and `common` ahead of the
/// call's own fields.
///
/// With `RECHECK`, it first repeats the level checks that `log`'s macros make before every call
/// of `Log::log`; either way the logger filters the record it receives.
///
/// Precondition: `common.len() == common_keys.len()`, which a debug build checks; a
/// `HasCommonLogFields` provider's postcondition gives it.
pub fn record<const RECHECK: bool>(
    level: Level,
    common_keys: &[&'static str],
    common: &[&dyn LogValue],
    event: LogEvent<'_>,
) {
    if RECHECK && (level > log::STATIC_MAX_LEVEL || level > log::max_level()) {
        return;
    }
    debug_assert_eq!(
        common.len(),
        common_keys.len(),
        "the common values do not match the common keys"
    );
    let site = event.site;
    let key_values = KeyValues {
        common_keys,
        common,
        keys: event.fields.keys(),
        values: event.fields.values(),
    };
    log::logger().log(
        &Record::builder()
            .level(level)
            .target(site.target)
            .args(event.message)
            .module_path_static(Some(site.module_path))
            .file_static(Some(site.file))
            .line(Some(site.line))
            .key_values(&key_values)
            .build(),
    );
}

/// The fields of one record, the common fields first, as a `log` key-value source.
///
/// `log`'s traits cannot be implemented on `cgp-log-extra`'s types outside both crates, so the
/// record borrows the fields through this local type.
struct KeyValues<'a> {
    common_keys: &'a [&'static str],
    common: &'a [&'a dyn LogValue],
    keys: &'a [&'static str],
    values: &'a [&'a dyn LogValue],
}

impl Source for KeyValues<'_> {
    fn visit<'kvs>(&'kvs self, visitor: &mut dyn VisitSource<'kvs>) -> Result<(), kv::Error> {
        let common = self.common_keys.iter().zip(self.common);
        let own = self.keys.iter().zip(self.values);
        for (key, value) in common.chain(own) {
            if let Some(value) = to_kv_value(*value) {
                visitor.visit_pair(Key::from_str(key), value)?;
            }
        }
        Ok(())
    }
}

/// `value` as `log` records it, or `None` for an absent value, whose pair the record leaves out.
///
/// The `Display` and `Any` values, and any kind `cgp-log-extra` adds later, are recorded through
/// the value's own `Display`, which `LogValue` requires. For a `Display` value that output is the
/// wrapped value's, and for an `Any` value it is the type's own.
fn to_kv_value(value: &dyn LogValue) -> Option<kv::Value<'_>> {
    Some(match value.log_value() {
        LogPrimitive::Str(value) => kv::Value::from(value),
        LogPrimitive::I64(value) => kv::Value::from(value),
        LogPrimitive::U64(value) => kv::Value::from(value),
        LogPrimitive::I128(value) => kv::Value::from(value),
        LogPrimitive::U128(value) => kv::Value::from(value),
        LogPrimitive::F64(value) => kv::Value::from(value),
        LogPrimitive::Bool(value) => kv::Value::from(value),
        LogPrimitive::Error(value) => kv::Value::from_dyn_error(value),
        LogPrimitive::Debug(value) => kv::Value::from_dyn_debug(value),
        LogPrimitive::Absent => return None,
        _ => kv::Value::from_dyn_display(value as &dyn Display),
    })
}
