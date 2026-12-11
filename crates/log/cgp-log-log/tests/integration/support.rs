//! The integration tests' shared fixtures: a `log` logger that captures each record it receives,
//! the function that installs it, and a provider of common fields.
//!
//! `log::set_logger` may be called once in a process, so every test in a binary shares the one
//! logger that [`capture`] installs, and each test reads only the records of its own targets.

use std::sync::{Mutex, OnceLock};

use cgp::core::log_extra::{CommonLogFieldsGetter, CommonLogFieldsGetterComponent, LogValue};
use cgp::prelude::*;
use log::kv::{self, Key, VisitSource, VisitValue};
use log::{Level, LevelFilter, Log, Metadata, Record};

/// A record as the logger received it: its level, target, module path, file, line, message, and
/// each key-value as `key=kind:value`, where the kind names the visitor method `log` called, so a
/// typed value shows its type.
#[derive(Clone, Debug, PartialEq)]
pub struct Received {
    pub level: Level,
    pub target: String,
    pub module_path: Option<String>,
    pub file: Option<String>,
    pub line: Option<u32>,
    pub message: String,
    pub fields: Vec<String>,
}

/// Captures the records it receives, and rejects in `enabled`, and so in `log`, the targets
/// `rejected` lists, as a real logger filters the records it receives.
pub struct Capture {
    pub rejected: &'static [&'static str],
    pub received: Mutex<Vec<Received>>,
}

impl Capture {
    /// The records received with `target`, in order.
    pub fn received(&self, target: &str) -> Vec<Received> {
        self.received
            .lock()
            .unwrap()
            .iter()
            .filter(|record| record.target == target)
            .cloned()
            .collect()
    }
}

impl Log for Capture {
    fn enabled(&self, metadata: &Metadata<'_>) -> bool {
        !self.rejected.contains(&metadata.target())
    }

    fn log(&self, record: &Record<'_>) {
        if !self.enabled(record.metadata()) {
            return;
        }
        let mut fields = Fields::default();
        record.key_values().visit(&mut fields).unwrap();
        self.received.lock().unwrap().push(Received {
            level: record.level(),
            target: record.target().to_owned(),
            module_path: record.module_path().map(str::to_owned),
            file: record.file().map(str::to_owned),
            line: record.line(),
            message: record.args().to_string(),
            fields: fields.0,
        });
    }

    fn flush(&self) {}
}

/// The process's capturing logger, installed with `max_level` as `log`'s global maximum on the
/// first call; every later call returns the same logger and leaves the maximum as it is.
pub fn capture(max_level: LevelFilter, rejected: &'static [&'static str]) -> &'static Capture {
    static CAPTURE: OnceLock<&'static Capture> = OnceLock::new();
    CAPTURE.get_or_init(|| {
        let capture = Box::leak(Box::new(Capture {
            rejected,
            received: Mutex::default(),
        }));
        log::set_logger(capture).unwrap();
        log::set_max_level(max_level);
        capture
    })
}

#[derive(Default)]
struct Fields(Vec<String>);

impl<'kvs> VisitSource<'kvs> for Fields {
    fn visit_pair(&mut self, key: Key<'kvs>, value: kv::Value<'kvs>) -> Result<(), kv::Error> {
        let mut kind = Kind(None);
        value.visit(&mut kind)?;
        let kind = kind.0.unwrap_or_else(|| format!("any:{value}"));
        self.0.push(format!("{key}={kind}"));
        Ok(())
    }
}

/// The kind and text of one value, from the visitor method `log` called for it.
struct Kind(Option<String>);

impl<'v> VisitValue<'v> for Kind {
    fn visit_any(&mut self, _: kv::Value<'_>) -> Result<(), kv::Error> {
        Ok(())
    }

    fn visit_u64(&mut self, value: u64) -> Result<(), kv::Error> {
        self.0 = Some(format!("u64:{value}"));
        Ok(())
    }

    fn visit_i64(&mut self, value: i64) -> Result<(), kv::Error> {
        self.0 = Some(format!("i64:{value}"));
        Ok(())
    }

    fn visit_u128(&mut self, value: u128) -> Result<(), kv::Error> {
        self.0 = Some(format!("u128:{value}"));
        Ok(())
    }

    fn visit_i128(&mut self, value: i128) -> Result<(), kv::Error> {
        self.0 = Some(format!("i128:{value}"));
        Ok(())
    }

    fn visit_f64(&mut self, value: f64) -> Result<(), kv::Error> {
        self.0 = Some(format!("f64:{value}"));
        Ok(())
    }

    fn visit_bool(&mut self, value: bool) -> Result<(), kv::Error> {
        self.0 = Some(format!("bool:{value}"));
        Ok(())
    }

    fn visit_str(&mut self, value: &str) -> Result<(), kv::Error> {
        self.0 = Some(format!("str:{value}"));
        Ok(())
    }

    fn visit_error(&mut self, err: &(dyn std::error::Error + 'static)) -> Result<(), kv::Error> {
        self.0 = Some(format!("error:{err}"));
        Ok(())
    }

    /// `log` passes a borrowed error here, and the default sends it to `visit_any`.
    fn visit_borrowed_error(
        &mut self,
        err: &'v (dyn std::error::Error + 'static),
    ) -> Result<(), kv::Error> {
        self.visit_error(err)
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

/// The capturing logger, which rejects the target of `log_quiet`. Every test in the binary takes
/// the logger through it, since the first call fixes the rejected targets.
pub fn logger() -> &'static Capture {
    capture(LevelFilter::Trace, &["recording::quiet"])
}
