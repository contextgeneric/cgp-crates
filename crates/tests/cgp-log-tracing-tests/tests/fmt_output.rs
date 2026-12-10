//! `tracing-subscriber`'s `fmt` prints the backend's events as it prints `tracing`'s own.

use std::io;
use std::sync::{Arc, Mutex};

use cgp_log_tracing_tests::{App, Greet};
use tracing_core::{Dispatch, dispatcher};

/// A writer into a shared buffer, which `fmt` takes as its output.
#[derive(Clone, Default)]
struct Buffer(Arc<Mutex<Vec<u8>>>);

impl io::Write for Buffer {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// The lines `fmt`, without time and colours, prints while `f` runs.
fn fmt_lines(f: impl FnOnce()) -> Vec<String> {
    let buffer = Buffer::default();
    let writer = buffer.clone();
    let subscriber = tracing_subscriber::fmt()
        .without_time()
        .with_ansi(false)
        .with_writer(move || writer.clone())
        .finish();
    dispatcher::with_default(&Dispatch::new(subscriber), f);
    let output = String::from_utf8(buffer.0.lock().unwrap().clone()).unwrap();
    output.lines().map(|line| line.trim().to_owned()).collect()
}

// Property: `fmt` prints a recorded call as its level, its target, its message, and its fields,
//   one line per event, the same line it prints for `tracing::info!` with that target, message,
//   and field.
// Sample: one INFO call with one numeric field, which `fmt` prints with each part of its line.
// Reaches: `fmt`'s default filter admits INFO, and `greet` logs at INFO with a `user_id` field,
//   from the library whose module path is its target.
#[test]
fn fmt_prints_the_backend_event_as_it_prints_tracing_info() {
    let lines = fmt_lines(|| {
        App::ada().greet();
        tracing::info!(target: "cgp_log_tracing_tests", user_id = 42u64, "Hello, Ada!");
    });

    assert_eq!(
        lines, ["INFO cgp_log_tracing_tests: Hello, Ada! user_id=42"; 2],
        "the backend's line, then tracing's own"
    );
}
