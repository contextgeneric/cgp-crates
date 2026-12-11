//! The integration tests' shared fixtures: a `slog` drain that captures each record it receives,
//! the loggers over it, the global logger with its provider, and a provider of common fields.

use std::fmt::Arguments;
use std::sync::{Arc, Mutex, OnceLock};

use cgp::core::log_extra::{CommonLogFieldsGetter, CommonLogFieldsGetterComponent, LogValue};
use cgp::prelude::*;
use cgp_log_slog::{GlobalSlogLoggerGetter, GlobalSlogLoggerGetterComponent};
use slog::{Drain, Key, Level, Never, OwnedKVList, Record, Serializer};

/// A record as the drain received it: its level, tag, module, file, line, message, and each
/// key-value as `key=kind:value`, where the kind names the `Serializer` method `slog` called, so a
/// typed value shows its type.
#[derive(Clone, Debug, PartialEq)]
pub struct Received {
    pub level: Level,
    pub tag: String,
    pub module: String,
    pub file: String,
    pub line: u32,
    pub message: String,
    pub fields: Vec<String>,
}

/// Captures every record it receives, and answers `is_enabled` for the levels at least as severe as
/// `enabled_from`, so a test can tell a record the logger drops from one the backend never passed on.
#[derive(Clone)]
pub struct Capture {
    pub enabled_from: Level,
    pub received: Arc<Mutex<Vec<Received>>>,
}

/// A drain that reports every level as enabled.
impl Default for Capture {
    fn default() -> Self {
        Self::enabled_from(Level::Trace)
    }
}

impl Capture {
    /// A drain that reports the levels at least as severe as `level` as enabled.
    pub fn enabled_from(level: Level) -> Self {
        Self {
            enabled_from: level,
            received: Arc::default(),
        }
    }

    /// The records received with `tag`, in order.
    pub fn received(&self, tag: &str) -> Vec<Received> {
        self.received
            .lock()
            .unwrap()
            .iter()
            .filter(|record| record.tag == tag)
            .cloned()
            .collect()
    }
}

impl Drain for Capture {
    type Ok = ();
    type Err = Never;

    fn log(&self, record: &Record<'_>, _: &OwnedKVList) -> Result<(), Never> {
        let mut fields = Fields::default();
        slog::KV::serialize(&record.kv(), record, &mut fields).unwrap();
        self.received.lock().unwrap().push(Received {
            level: record.level(),
            tag: record.tag().to_owned(),
            module: record.module().to_owned(),
            file: record.file().to_owned(),
            line: record.line(),
            message: record.msg().to_string(),
            fields: fields.0,
        });
        Ok(())
    }

    fn is_enabled(&self, level: Level) -> bool {
        level.is_at_least(self.enabled_from)
    }
}

/// A logger whose records pass `slog::LevelFilter` at `level` before they reach `capture`.
pub fn filtered_logger(capture: &Capture, level: Level) -> slog::Logger {
    let drain = slog::LevelFilter::new(capture.clone(), level).ignore_res();
    slog::Logger::root(drain, slog::o!())
}

/// A logger whose records all reach `capture`.
pub fn logger(capture: &Capture) -> slog::Logger {
    slog::Logger::root(capture.clone(), slog::o!())
}

#[derive(Default)]
struct Fields(Vec<String>);

impl Fields {
    fn push(&mut self, key: Key, kind: &str, value: impl std::fmt::Display) -> slog::Result {
        self.0.push(format!("{key}={kind}:{value}"));
        Ok(())
    }
}

impl Serializer for Fields {
    fn emit_arguments(&mut self, key: Key, value: &Arguments<'_>) -> slog::Result {
        self.push(key, "fmt", value)
    }

    fn emit_u64(&mut self, key: Key, value: u64) -> slog::Result {
        self.push(key, "u64", value)
    }

    fn emit_i64(&mut self, key: Key, value: i64) -> slog::Result {
        self.push(key, "i64", value)
    }

    fn emit_u128(&mut self, key: Key, value: u128) -> slog::Result {
        self.push(key, "u128", value)
    }

    fn emit_i128(&mut self, key: Key, value: i128) -> slog::Result {
        self.push(key, "i128", value)
    }

    fn emit_f64(&mut self, key: Key, value: f64) -> slog::Result {
        self.push(key, "f64", value)
    }

    fn emit_bool(&mut self, key: Key, value: bool) -> slog::Result {
        self.push(key, "bool", value)
    }

    fn emit_str(&mut self, key: Key, value: &str) -> slog::Result {
        self.push(key, "str", value)
    }

    fn emit_error(&mut self, key: Key, error: &(dyn std::error::Error + 'static)) -> slog::Result {
        self.push(key, "error", error)
    }
}

/// The common fields of a context with a `request_id` field: that field alone, under its name.
#[cgp_impl(new RequestIdFields)]
impl CommonLogFieldsGetter {
    const COMMON_LOG_KEYS: &'static [&'static str] = &["request_id"];

    fn with_common_log_values<R>(
        &self,
        #[implicit] request_id: &u64,
        f: impl FnOnce(&[&dyn LogValue]) -> R,
    ) -> R {
        f(&[request_id])
    }
}

/// The drain behind the global logger, and that logger.
pub fn global() -> &'static (Capture, slog::Logger) {
    static GLOBAL: OnceLock<(Capture, slog::Logger)> = OnceLock::new();
    GLOBAL.get_or_init(|| {
        let capture = Capture::default();
        let logger = logger(&capture);
        (capture, logger)
    })
}

/// The provider of the global logger, which logs to [`global`]'s drain.
#[cgp_impl(new GlobalCapture)]
impl GlobalSlogLoggerGetter {
    fn global_slog_logger() -> &'static slog::Logger {
        &global().1
    }
}
