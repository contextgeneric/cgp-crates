//! End-to-end tests of `cgp-log-log` under `env_logger`.
//!
//! The library holds the context, the `#[handle_log]` functions the tests call, and a writer that
//! collects what `env_logger` prints. `log` takes one logger per process, so each test binary under
//! `tests/` installs its own `env_logger` and holds a single test.

use std::cell::Cell;
use std::io;
use std::sync::{Arc, Mutex};

use cgp::core::log_extra::NoCommonLogFields;
use cgp::prelude::*;
use cgp_log_log::LogToLog;

/// A context that joins `DefaultNamespace` and wires `LogToLog` for both loggers and the filter by
/// their paths, without common fields.
#[derive(HasField)]
pub struct App {
    /// The name the greeting logs.
    pub name: String,
}

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.core.log.[logger, filter]: LogToLog,
        @cgp.core.log.fields: NoCommonLogFields,
    }
}

impl App {
    /// An `App` named Ada.
    pub fn ada() -> Self {
        Self {
            name: "Ada".to_owned(),
        }
    }
}

/// Counts the evaluations of the expressions a call passes.
#[derive(Default)]
pub struct Counter(pub Cell<u32>);

impl Counter {
    /// Counts one evaluation and returns the count.
    pub fn bump(&self) -> u32 {
        self.0.set(self.0.get() + 1);
        self.0.get()
    }
}

/// Logs a greeting at INFO, with a `user_id` field.
#[cgp_fn]
#[handle_log]
pub fn greet(&self, #[implicit] name: &str) {
    log_info!(user_id = 42u64; "Hello, {name}!");
}

/// Logs at DEBUG with the target `e2e::admitted`, counting its field's evaluations.
#[cgp_fn]
#[handle_log]
pub fn log_admitted(&self, counter: &Counter) {
    log_debug!(target: "e2e::admitted", n = counter.bump(); "admitted");
}

/// Logs at DEBUG with the target `e2e::dropped`, counting its field's evaluations.
#[cgp_fn]
#[handle_log]
pub fn log_dropped(&self, counter: &Counter) {
    log_debug!(target: "e2e::dropped", n = counter.bump(); "dropped");
}

/// A writer into a shared buffer, which `env_logger` takes as its output.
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

/// Installs `env_logger` with `filters`, writing into a new buffer, and returns the buffer.
pub fn install_env_logger(filters: &str) -> Buffer {
    let buffer = Buffer::default();
    env_logger::Builder::new()
        .parse_filters(filters)
        .target(env_logger::Target::Pipe(Box::new(buffer.clone())))
        .try_init()
        .unwrap();
    buffer
}
