//! End-to-end tests of `cgp-log-slog` under `slog-term`.
//!
//! The library holds the context, the `#[handle_log]` functions the tests call, and a `slog-term`
//! logger writing into a buffer. Each context holds its own logger, so the tests share no state.

use std::io;
use std::sync::{Arc, Mutex};

use cgp::core::field::impls::UseField;
use cgp::core::log::{
    CommonLogFieldsGetterComponent, LogFilterComponent, LoggerComponent, NoCommonLogFields,
};
use cgp::prelude::*;
use cgp_log_slog::{LogToSlog, SlogLoggerGetterComponent};
use slog::Drain;

/// A context that logs through `LogToSlog` to the logger it holds, without common fields.
#[derive(HasField)]
pub struct App {
    /// The name the greeting logs.
    pub name: String,
    /// The logger the context's calls log to.
    pub slog_logger: slog::Logger,
}

delegate_components! {
    App {
        [LoggerComponent, LogFilterComponent]: LogToSlog,
        SlogLoggerGetterComponent: UseField<Symbol!("slog_logger")>,
        CommonLogFieldsGetterComponent: NoCommonLogFields,
    }
}

/// Logs a greeting at INFO, with a `user_id` field.
#[cgp_fn]
#[handle_log]
pub fn greet(&self, #[implicit] name: &str) {
    log_info!(user_id = 42u64; "Hello, {name}!");
}

/// Logs at WARN, with a `code` field.
#[cgp_fn]
#[handle_log]
pub fn warn_code(&self) {
    log_warn!(code = 7u64; "warned");
}

/// A writer into a shared buffer, which `slog-term` takes as its output.
#[derive(Clone, Default)]
pub struct Buffer(pub Arc<Mutex<Vec<u8>>>);

impl Buffer {
    /// The lines written so far, trimmed.
    pub fn lines(&self) -> Vec<String> {
        let output = String::from_utf8(self.0.lock().unwrap().clone()).unwrap();
        output.lines().map(|line| line.trim().to_owned()).collect()
    }
}

impl io::Write for Buffer {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// A logger whose `slog-term` full format, without timestamps, writes into `buffer`, behind a
/// `slog::LevelFilter` at `level`.
pub fn term_logger(buffer: &Buffer, level: slog::Level) -> slog::Logger {
    let decorator = slog_term::PlainSyncDecorator::new(buffer.clone());
    let drain = slog_term::FullFormat::new(decorator)
        .use_custom_timestamp(|_| Ok(()))
        .build()
        .fuse();
    slog::Logger::root(slog::LevelFilter::new(drain, level).fuse(), slog::o!())
}
