//! The `slog` level of each log level that the backend serves.

use cgp::core::log::{AnyLogLevel, LevelDebug, LevelError, LevelInfo, LevelTrace, LevelWarn};
use slog::Level;

/// The `slog` level of a log level: implemented for `cgp-log`'s five level types and
/// `AnyLogLevel`, and open to a level type of a user's own.
///
/// Property: for all five level types `L`, `L.slog_level() == AnyLogLevel::from(L).slog_level()`,
/// so a call at a level chosen at runtime reaches `slog` at the level a static call would.
pub trait AsSlogLevel {
    /// The `slog` level this level logs at.
    fn slog_level(&self) -> Level;
}

macro_rules! slog_levels {
    ($($ty:ident => $level:ident),* $(,)?) => {
        $(impl AsSlogLevel for $ty {
            fn slog_level(&self) -> Level {
                Level::$level
            }
        })*
    };
}

slog_levels!(
    LevelTrace => Trace,
    LevelDebug => Debug,
    LevelInfo => Info,
    LevelWarn => Warning,
    LevelError => Error,
);

impl AsSlogLevel for AnyLogLevel {
    fn slog_level(&self) -> Level {
        match self {
            AnyLogLevel::Trace => Level::Trace,
            AnyLogLevel::Debug => Level::Debug,
            AnyLogLevel::Info => Level::Info,
            AnyLogLevel::Warn => Level::Warning,
            AnyLogLevel::Error => Level::Error,
        }
    }
}
