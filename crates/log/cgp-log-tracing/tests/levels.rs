//! The level tables of `AsTracingLevel`.

use cgp::core::log::{AnyLogLevel, LevelDebug, LevelError, LevelInfo, LevelTrace, LevelWarn};
use cgp_log_tracing::AsTracingLevel;

// Property: for all five standard levels L, L and AnyLogLevel::from(L) map to the same tracing
// level, so a call at a runtime level reaches tracing as a call at the static level would.
fn check_tracing_level_agrees<L: AsTracingLevel + Copy + Into<AnyLogLevel>>(level: L) {
    let any: AnyLogLevel = level.into();
    assert_eq!(
        level.tracing_level(),
        any.tracing_level(),
        "tracing level of {any:?}"
    );
}

#[test]
fn tracing_levels_agree_for_level_types_and_any_log_level() {
    check_tracing_level_agrees(LevelTrace);
    check_tracing_level_agrees(LevelDebug);
    check_tracing_level_agrees(LevelInfo);
    check_tracing_level_agrees(LevelWarn);
    check_tracing_level_agrees(LevelError);
}
