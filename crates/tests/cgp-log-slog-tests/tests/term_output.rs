//! `slog-term` prints the backend's records as it prints `slog`'s own.

use cgp_log_slog_tests::{App, Buffer, Greet, term_logger};

// Property: `slog-term` prints a recorded call as its level, message, and key-values, the same
//   line it prints for `slog::info!` with that message and key-value.
// Sample: one INFO call with one numeric field, which `slog-term` prints with each part of its
//   line.
// Reaches: the logger lacks a filter, and `greet` logs at INFO, which the compile-time maximum of a
//   debug or a release build admits.
#[test]
fn slog_term_prints_the_backend_record_as_it_prints_slog_info() {
    let buffer = Buffer::default();
    let logger = term_logger(&buffer);
    App {
        name: "Ada".to_owned(),
        slog_logger: logger.clone(),
    }
    .greet();
    slog::info!(logger, "Hello, Ada!"; "user_id" => 42u64);

    let lines = buffer.lines();
    assert_eq!(lines.len(), 2, "two lines are printed: {lines:?}");
    assert_eq!(lines[0], lines[1], "the backend's line, then slog's own");
    assert!(
        lines[0].contains("Hello, Ada!") && lines[0].contains("user_id: 42"),
        "the line names the message and the field: {lines:?}"
    );
}
