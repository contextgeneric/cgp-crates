//! `LogToSlog`, the provider that a context wires for `CanFilterLog` and `CanLog`.

use cgp::core::log::{
    HasCommonLogFields, LogEvent, LogEventWithContext, LogFilter, LogFilterComponent, LogSite,
    Logger, LoggerComponent,
};
use cgp::prelude::*;

use crate::record::{enabled, record};
use crate::{AsSlogLevel, HasGlobalSlogLogger, HasSlogLogger};

/// The `slog` backend, a provider of `LogFilter` and of `Logger` for `LogEvent` and
/// `LogEventWithContext`.
///
/// `slog` keeps its loggers in values that a context holds, so the filter, which lacks a context
/// value, checks only `slog`'s compile-time maximum level; the logger's drains filter the record in
/// `log`, after the call's fields have been evaluated. `RECHECK` decides whether `log` repeats that
/// maximum level and asks the logger's `is_enabled` before it builds the record: by default it
/// trusts its caller to have asked `log_enabled`, and `LogToSlog<true>` repeats both checks.
///
/// A context that logs through it from a function with a receiver wires `HasSlogLogger` and
/// `CommonLogFieldsGetterComponent`, and one that logs from a function without a receiver wires
/// `HasGlobalSlogLogger`.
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
impl<'a, L, const RECHECK: bool> Logger<L, LogEventWithContext<'a, Self>>
where
    L: AsSlogLevel,
{
    fn log(level: L, event: LogEventWithContext<'a, Self>) {
        let level = level.slog_level();
        let logger = event.context.slog_logger();
        event.context.with_common_log_values(|common| {
            record::<RECHECK>(level, logger, Self::COMMON_LOG_KEYS, common, event.event)
        })
    }
}
