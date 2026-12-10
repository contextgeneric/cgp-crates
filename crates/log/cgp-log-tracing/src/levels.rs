use cgp::core::log::{AnyLogLevel, LevelDebug, LevelError, LevelInfo, LevelTrace, LevelWarn};
use tracing_core::Level;

/// The `tracing` level of a log level: implemented for `cgp-log`'s five level types and
/// `AnyLogLevel`, and open to a level type of a user's own.
pub trait AsTracingLevel {
    /// The `tracing` level this level logs at.
    fn tracing_level(&self) -> Level;
}

macro_rules! tracing_levels {
    ($($ty:ident => $level:ident),* $(,)?) => {
        $(impl AsTracingLevel for $ty {
            fn tracing_level(&self) -> Level {
                Level::$level
            }
        })*
    };
}

tracing_levels!(
    LevelTrace => TRACE,
    LevelDebug => DEBUG,
    LevelInfo => INFO,
    LevelWarn => WARN,
    LevelError => ERROR,
);

impl AsTracingLevel for AnyLogLevel {
    fn tracing_level(&self) -> Level {
        match self {
            AnyLogLevel::Trace => Level::TRACE,
            AnyLogLevel::Debug => Level::DEBUG,
            AnyLogLevel::Info => Level::INFO,
            AnyLogLevel::Warn => Level::WARN,
            AnyLogLevel::Error => Level::ERROR,
        }
    }
}
