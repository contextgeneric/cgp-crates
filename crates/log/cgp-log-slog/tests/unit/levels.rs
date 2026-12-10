//! The level tables of `AsSlogLevel`.

use cgp::core::log::{AnyLogLevel, LevelDebug, LevelError, LevelInfo, LevelTrace, LevelWarn};
use cgp_log_slog::AsSlogLevel;

// Property: the law of `AsSlogLevel`, over the five standard level types.
fn check_slog_level_agrees<L: AsSlogLevel + Copy + Into<AnyLogLevel>>(level: L) {
    let any: AnyLogLevel = level.into();
    assert_eq!(
        level.slog_level(),
        any.slog_level(),
        "slog level of {any:?}"
    );
}

#[test]
fn slog_levels_agree_for_level_types_and_any_log_level() {
    check_slog_level_agrees(LevelTrace);
    check_slog_level_agrees(LevelDebug);
    check_slog_level_agrees(LevelInfo);
    check_slog_level_agrees(LevelWarn);
    check_slog_level_agrees(LevelError);
}
