//! The level tables of `AsLogLevel`.

use cgp::core::log::{AnyLogLevel, LevelDebug, LevelError, LevelInfo, LevelTrace, LevelWarn};
use cgp_log_log::AsLogLevel;

// Property: the law of `AsLogLevel`, over the five standard level types.
fn check_log_level_agrees<L: AsLogLevel + Copy + Into<AnyLogLevel>>(level: L) {
    let any: AnyLogLevel = level.into();
    assert_eq!(level.log_level(), any.log_level(), "log level of {any:?}");
}

#[test]
fn log_levels_agree_for_level_types_and_any_log_level() {
    check_log_level_agrees(LevelTrace);
    check_log_level_agrees(LevelDebug);
    check_log_level_agrees(LevelInfo);
    check_log_level_agrees(LevelWarn);
    check_log_level_agrees(LevelError);
}
