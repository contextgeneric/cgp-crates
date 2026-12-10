//! The `log` level of each log level that the backend serves.

use cgp::core::log::{AnyLogLevel, LevelDebug, LevelError, LevelInfo, LevelTrace, LevelWarn};
use log::Level;

/// The `log` level of a log level: implemented for `cgp-log`'s five level types and
/// `AnyLogLevel`, and open to a level type of a user's own.
///
/// Property: for all five level types `L`, `L.log_level() == AnyLogLevel::from(L).log_level()`,
/// so a call at a level chosen at runtime reaches `log` at the level a static call would.
pub trait AsLogLevel {
    /// The `log` level this level logs at.
    fn log_level(&self) -> Level;
}

macro_rules! log_levels {
    ($($ty:ident => $level:ident),* $(,)?) => {
        $(impl AsLogLevel for $ty {
            fn log_level(&self) -> Level {
                Level::$level
            }
        })*
    };
}

log_levels!(
    LevelTrace => Trace,
    LevelDebug => Debug,
    LevelInfo => Info,
    LevelWarn => Warn,
    LevelError => Error,
);

impl AsLogLevel for AnyLogLevel {
    fn log_level(&self) -> Level {
        match self {
            AnyLogLevel::Trace => Level::Trace,
            AnyLogLevel::Debug => Level::Debug,
            AnyLogLevel::Info => Level::Info,
            AnyLogLevel::Warn => Level::Warn,
            AnyLogLevel::Error => Level::Error,
        }
    }
}
