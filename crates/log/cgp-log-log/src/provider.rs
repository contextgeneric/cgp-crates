//! `LogToLog`, the provider that a context wires for `CanFilterLog`, `CanLog`, and
//! `CanLogWithContext`.

use cgp::core::log::{Logger, LoggerComponent, LoggerWithContext, LoggerWithContextComponent};
use cgp::core::log_extra::{HasCommonLogFields, LogEvent, LogFilter, LogFilterComponent, LogSite};
use cgp::prelude::*;

use crate::AsLogLevel;
use crate::record::{enabled, record};

/// The `log` backend, a provider of `LogFilter`, `Logger`, and `LoggerWithContext`.
///
/// Its filter checks `log`'s maximum levels and asks the global logger's `enabled`, as `log`'s
/// `log_enabled!` macro does, so a call that the logger rejects by its target evaluates nothing.
/// `RECHECK` decides whether the loggers repeat the level checks that `log`'s own macros make: by
/// default they trust their caller to have asked `log_enabled`, as the magic macros do, and
/// `LogToLog<true>` repeats them, for a context whose filter is wired to another provider or that
/// calls a logger directly. Either way the global logger filters the record it receives.
///
/// A context that logs through it from a function with a receiver also wires its common fields: at
/// `@cgp.core.log.fields` in `DefaultNamespace`, or by `CommonLogFieldsGetterComponent` outside it,
/// to `NoCommonLogFields` when it lacks them.
///
/// A context in `DefaultNamespace` can wire it and its common fields in one entry through
/// [`LogToLogComponents`](crate::LogToLogComponents).
pub struct LogToLog<const RECHECK: bool = false>;

#[cgp_impl(LogToLog<RECHECK>)]
impl<L, const RECHECK: bool> LogFilter<L>
where
    L: AsLogLevel,
{
    fn log_enabled(level: &L, site: &'static LogSite, _keys: &[&'static str]) -> bool {
        enabled(level.log_level(), site.target)
    }
}

/// A call without a receiver lacks a context to ask for the common fields, so its record carries
/// only the call's own.
#[cgp_impl(LogToLog<RECHECK>)]
impl<'a, L, const RECHECK: bool> Logger<L, LogEvent<'a>>
where
    L: AsLogLevel,
{
    fn log(level: L, event: LogEvent<'a>) {
        record::<RECHECK>(level.log_level(), &[], &[], event)
    }
}

/// A call with a receiver records the context's common fields ahead of its own.
#[cgp_impl(LogToLog<RECHECK>)]
#[uses(HasCommonLogFields)]
impl<'a, L, const RECHECK: bool> LoggerWithContext<L, LogEvent<'a>>
where
    L: AsLogLevel,
{
    fn log_with_context(&self, level: L, event: LogEvent<'a>) {
        let level = level.log_level();
        self.with_common_log_values(|common| {
            record::<RECHECK>(level, Self::COMMON_LOG_KEYS, common, event)
        })
    }
}
