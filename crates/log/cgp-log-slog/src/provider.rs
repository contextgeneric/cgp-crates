//! `LogToSlog`, the provider that a context wires for `CanFilterLog`, `CanLog`, and
//! `CanLogWithContext`.

use cgp::core::log::{Logger, LoggerComponent, LoggerWithContext, LoggerWithContextComponent};
use cgp::core::log_extra::{HasCommonLogFields, LogEvent, LogFilter, LogFilterComponent, LogSite};
use cgp::prelude::*;

use crate::record::{enabled, record};
use crate::{AsSlogLevel, HasGlobalSlogLogger, HasSlogLogger};

/// The `slog` backend, a provider of `LogFilter`, `Logger`, and `LoggerWithContext`.
///
/// `slog` keeps its loggers in values that a context holds, so the filter, which lacks a context
/// value, checks only `slog`'s compile-time maximum level, and the `slog::Logger`'s drains filter
/// each record after the call's fields have been evaluated. `RECHECK` decides whether the backend's
/// loggers repeat that maximum level and ask the `slog::Logger`'s `is_enabled` before they build
/// the record: by default they trust their caller to have asked `log_enabled`, and
/// `LogToSlog<true>` repeats both checks.
///
/// A context that logs through it from a function with a receiver wires `HasSlogLogger` and its
/// common fields, and one that logs from a function without a receiver wires `HasGlobalSlogLogger`.
/// In `DefaultNamespace` the getters sit at `@cgp.log.slog` and the common fields at
/// `@cgp.core.log.fields`.
///
/// A context in `DefaultNamespace` can wire it and its common fields in one entry through
/// [`LogToSlogComponents`](crate::LogToSlogComponents).
pub struct LogToSlog<const RECHECK: bool = false>;

#[cgp_impl(LogToSlog<RECHECK>)]
impl<L, const RECHECK: bool> LogFilter<L>
where
    L: AsSlogLevel,
{
    fn log_enabled(level: &L, _site: &'static LogSite, _keys: &[&'static str]) -> bool {
        enabled(level.slog_level())
    }
}

/// A call without a receiver logs to the context's global logger, with only the call's own fields.
#[cgp_impl(LogToSlog<RECHECK>)]
#[uses(HasGlobalSlogLogger)]
impl<'a, L, const RECHECK: bool> Logger<L, LogEvent<'a>>
where
    L: AsSlogLevel,
{
    fn log(level: L, event: LogEvent<'a>) {
        record::<RECHECK>(
            level.slog_level(),
            Self::global_slog_logger(),
            &[],
            &[],
            event,
        )
    }
}

/// A call with a receiver logs to the context's logger, with the context's common fields ahead of
/// its own.
#[cgp_impl(LogToSlog<RECHECK>)]
#[uses(HasSlogLogger, HasCommonLogFields)]
impl<'a, L, const RECHECK: bool> LoggerWithContext<L, LogEvent<'a>>
where
    L: AsSlogLevel,
{
    fn log_with_context(&self, level: L, event: LogEvent<'a>) {
        let level = level.slog_level();
        let logger = self.slog_logger();
        self.with_common_log_values(|common| {
            record::<RECHECK>(level, logger, Self::COMMON_LOG_KEYS, common, event)
        })
    }
}
