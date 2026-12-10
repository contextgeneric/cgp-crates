//! `env_logger` prints the backend's records as it prints `log`'s own.

use cgp_log_log_tests::{App, Greet, install_env_logger};

// Property: `env_logger` prints a recorded call as its level, target, message, and key-values,
//   the same line it prints for `log::info!` with that target, message, and key-value.
// Sample: one INFO call with one numeric field, which `env_logger` prints with each part of its
//   line.
// Reaches: the `info` directive admits INFO, and `greet` logs at INFO with a `user_id` field, from
//   the library whose module path is its target.
#[test]
fn env_logger_prints_the_backend_record_as_it_prints_log_info() {
    let buffer = install_env_logger("info");
    App::ada().greet();
    log::info!(target: "cgp_log_log_tests", user_id = 42u64; "Hello, Ada!");

    let lines = buffer.lines();
    assert_eq!(lines.len(), 2, "two lines are printed: {lines:?}");
    assert_eq!(lines[0], lines[1], "the backend's line, then log's own");
    assert!(
        lines[0].contains("cgp_log_log_tests") && lines[0].contains("Hello, Ada! user_id=42"),
        "the line names the target, the message, and the field: {lines:?}"
    );
}
