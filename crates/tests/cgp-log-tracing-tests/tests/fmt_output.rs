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

// Property: `fmt`, without time and colours, prints a recorded call as its level, its target, its
//   message, and its fields, one line per event, as it prints an event from `tracing::info!`.
// Reaches: `fmt`'s default filter admits INFO, and `greet` logs at INFO with a `user_id` field.
#[test]
fn fmt_prints_the_level_target_message_and_fields() {
    let buffer = Buffer::default();
    let writer = buffer.clone();
    let subscriber = tracing_subscriber::fmt()
        .without_time()
        .with_ansi(false)
        .with_writer(move || writer.clone())
        .finish();
    dispatcher::with_default(&Dispatch::new(subscriber), || App::ada().greet());

    let output = String::from_utf8(buffer.0.lock().unwrap().clone()).unwrap();
    assert_eq!(
        output.trim(),
        "INFO cgp_log_tracing_tests: Hello, Ada! user_id=42"
    );
}
