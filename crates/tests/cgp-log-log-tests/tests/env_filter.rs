//! `env_logger`'s filter directives stop a call before its fields are evaluated.

use cgp_log_log_tests::{App, Counter, LogAdmitted, LogDropped, install_env_logger};

// Property: under `env_logger`'s `warn,e2e::admitted=debug`, a DEBUG call at the admitted target
//   is printed, and one at another target is dropped before its field is evaluated.
// Sample: one DEBUG call at a target the directive admits and one at a target the default rejects,
//   the two classes a target directive separates.
// Relies on: `LogToLog`'s filter asks the logger's `enabled` (its integration tests).
// Reaches: `env_logger` sets `log`'s global maximum level to DEBUG, the most verbose level its
//   directives name, so both calls pass the level check and reach the logger's `enabled`, which
//   decides by target.
#[test]
fn target_directive_drops_a_call_before_its_fields_run() {
    let buffer = install_env_logger("warn,e2e::admitted=debug");
    let (admitted, dropped) = (Counter::default(), Counter::default());
    let app = App::ada();
    app.log_admitted(&admitted);
    app.log_dropped(&dropped);

    let lines = buffer.lines();
    assert_eq!(lines.len(), 1, "one line is printed: {lines:?}");
    assert!(
        lines[0].contains("e2e::admitted") && lines[0].contains("admitted n=1"),
        "the admitted call is printed: {lines:?}"
    );
    assert_eq!(dropped.0.get(), 0, "the dropped call evaluates nothing");
}
