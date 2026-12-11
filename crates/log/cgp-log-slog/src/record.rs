//! The filter's decision and the record that a context's `slog::Logger` receives.

use cgp::core::log_extra::{LogEvent, LogPrimitive, LogValue};
use slog::{
    BorrowedKV, Drain, KV, Level, Logger, Record, RecordLocation, RecordStatic, Serializer,
};

/// Whether a call at `level` passes `slog`'s compile-time maximum level, which `slog`'s own macros
/// check before they build a record.
///
/// `__slog_static_max_level` is `slog`'s hidden function behind those macros' check, since `slog`
/// does not expose the level as a constant.
pub fn enabled(level: Level) -> bool {
    level.as_usize() <= slog::__slog_static_max_level().as_usize()
}

/// Records `event` at `level` to `logger`, with `common_keys` and `common` ahead of the call's own
/// fields.
///
/// With `RECHECK`, it first repeats `slog`'s compile-time maximum level and asks the logger's
/// `is_enabled`; either way the logger's drains filter the record they receive.
///
/// Precondition: `common.len() == common_keys.len()`, which a debug build checks; a
/// `HasCommonLogFields` provider's postcondition gives it.
pub fn record<const RECHECK: bool>(
    level: Level,
    logger: &Logger,
    common_keys: &[&'static str],
    common: &[&dyn LogValue],
    event: LogEvent<'_>,
) {
    if RECHECK && !(enabled(level) && logger.is_enabled(level)) {
        return;
    }
    debug_assert_eq!(
        common.len(),
        common_keys.len(),
        "the common values do not match the common keys"
    );
    let site = event.site;
    // `slog` builds these from its macros; `RecordStatic`'s and `RecordLocation`'s fields are
    // public but hidden, and `Record::new` documents this runtime use.
    let location = RecordLocation {
        file: site.file,
        line: site.line,
        column: 0,
        function: "",
        module: site.module_path,
    };
    let record_static = RecordStatic {
        location: &location,
        tag: site.target,
        level,
    };
    let key_values = KeyValues {
        common_keys,
        common,
        keys: event.fields.keys(),
        values: event.fields.values(),
    };
    logger.log(&Record::new(
        &record_static,
        &event.message,
        BorrowedKV(&key_values),
    ));
}

/// The fields of one record, the common fields first, as `slog` key-values.
///
/// `slog`'s traits cannot be implemented on `cgp-log-extra`'s types outside both crates, so the
/// record borrows the fields through this local type.
struct KeyValues<'a> {
    common_keys: &'a [&'static str],
    common: &'a [&'a dyn LogValue],
    keys: &'a [&'static str],
    values: &'a [&'a dyn LogValue],
}

impl KV for KeyValues<'_> {
    fn serialize(&self, _record: &Record<'_>, serializer: &mut dyn Serializer) -> slog::Result {
        let common = self.common_keys.iter().zip(self.common);
        let own = self.keys.iter().zip(self.values);
        for (&key, &value) in common.chain(own) {
            emit(serializer, key, value)?;
        }
        Ok(())
    }
}

/// Emits `value` under `key` through its typed `Serializer` method, or nothing for an absent
/// value.
///
/// The `Display` and `Any` values, and any kind `cgp-log-extra` adds later, are emitted through the
/// value's own `Display`, which `LogValue` requires. For a `Display` value that output is the
/// wrapped value's, and for an `Any` value it is the type's own.
fn emit(serializer: &mut dyn Serializer, key: &'static str, value: &dyn LogValue) -> slog::Result {
    match value.log_value() {
        LogPrimitive::Str(value) => serializer.emit_str(key, value),
        LogPrimitive::I64(value) => serializer.emit_i64(key, value),
        LogPrimitive::U64(value) => serializer.emit_u64(key, value),
        LogPrimitive::I128(value) => serializer.emit_i128(key, value),
        LogPrimitive::U128(value) => serializer.emit_u128(key, value),
        LogPrimitive::F64(value) => serializer.emit_f64(key, value),
        LogPrimitive::Bool(value) => serializer.emit_bool(key, value),
        LogPrimitive::Error(value) => serializer.emit_error(key, value),
        LogPrimitive::Debug(value) => serializer.emit_arguments(key, &format_args!("{value:?}")),
        LogPrimitive::Absent => Ok(()),
        _ => serializer.emit_arguments(key, &format_args!("{value}")),
    }
}
