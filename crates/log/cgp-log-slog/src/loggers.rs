//! The components through which a context gives the backend its `slog::Logger`.

use cgp::prelude::*;
use slog::Logger;

/// The `slog::Logger` a context logs to from a function with a receiver, which the context wires,
/// such as to `UseField<Symbol!("slog_logger")>`.
#[cgp_getter]
pub trait HasSlogLogger {
    /// The logger this context's calls with a receiver log to.
    fn slog_logger(&self) -> &Logger;
}

/// The `slog::Logger` a context logs to from a function without a receiver. Only a context whose
/// functions without a receiver log through `LogToSlog` wires it.
#[cgp_component(GlobalSlogLoggerGetter)]
pub trait HasGlobalSlogLogger {
    /// The logger this context's calls without a receiver log to.
    fn global_slog_logger() -> &'static Logger;
}
