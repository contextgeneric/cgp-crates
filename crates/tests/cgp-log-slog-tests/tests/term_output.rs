//! `slog-term` prints the backend's records as it prints `slog`'s own, behind a level filter.

use cgp_log_slog_tests::{App, Buffer, Greet, WarnCode, term_logger};

// Property: `slog-term` prints a recorded call as its level, message, and key-values, the same
//   line it prints for `slog::info!` with that message and key-value.
// Sample: one INFO call with one numeric field, which `slog-term` prints with each part of its
//   line.
// Reaches: the logger's filter admits INFO, and `greet` logs at INFO, which the compile-time
//   maximum of a debug or a release build admits.
#[test]
fn slog_term_prints_the_backend_record_as_it_prints_slog_info() {
    let buffer = Buffer::default();
    let logger = term_logger(&buffer, slog::Level::Info);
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

// Property: a `slog::LevelFilter` in front of `slog-term` drops the backend's records below its
//   level and prints those at or above it.
// Sample: one INFO call and one WARN call under a WARNING filter, one on each side of its level.
// Reaches: both calls pass the compile-time maximum, so the filter in the logger decides.
#[test]
fn level_filter_drops_records_below_its_level() {
    let buffer = Buffer::default();
    let app = App {
        name: "Ada".to_owned(),
        slog_logger: term_logger(&buffer, slog::Level::Warning),
    };
    app.greet();
    app.warn_code();

    let lines = buffer.lines();
    assert_eq!(lines.len(), 1, "one line is printed: {lines:?}");
    assert!(
        lines[0].contains("warned") && lines[0].contains("code: 7"),
        "the WARN call is printed: {lines:?}"
    );
}
