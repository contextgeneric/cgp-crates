//! `LogToTracing`, the provider that a context wires for `CanFilterLog`, `CanLog`, and
//! `CanLogWithContext`.

use cgp::core::log::{Logger, LoggerComponent, LoggerWithContext, LoggerWithContextComponent};
use cgp::core::log_extra::{HasCommonLogFields, LogEvent, LogFilter, LogFilterComponent, LogSite};
use cgp::prelude::*;

use crate::record::{enabled_metadata, record};
use crate::{AsTracingLevel, CommonKeys};

/// The `tracing` backend, a provider of `LogFilter`, `Logger`, and `LoggerWithContext`.
///
/// Its filter checks `tracing`'s level filters and the site's cached interest, and asks the current
/// subscriber only when that interest cannot decide. `RECHECK` decides whether the loggers repeat
/// those checks: by default they trust their caller to have asked `log_enabled`, as the magic
/// macros do, and `LogToTracing<true>` repeats them, for a context whose filter is wired to another
/// provider or that calls a logger directly.
///
/// A context that wires it also wires its common fields, since the callsite of each site names the
/// context's common keys: at `@cgp.core.log.fields` in `DefaultNamespace`, or by
/// `CommonLogFieldsGetterComponent` outside it, to `NoCommonLogFields` when it has none.
///
/// A context in `DefaultNamespace` can wire it and its common fields in one entry through
/// [`LogToTracingComponents`](crate::LogToTracingComponents).
pub struct LogToTracing<const RECHECK: bool = false>;

#[cgp_impl(LogToTracing<RECHECK>)]
#[uses(HasCommonLogFields)]
impl<L, const RECHECK: bool> LogFilter<L>
where
    L: AsTracingLevel,
{
    fn log_enabled(level: &L, site: &'static LogSite, keys: &[&'static str]) -> bool {
        let common = const { CommonKeys::new(Self::COMMON_LOG_KEYS) };
        enabled_metadata(level.tracing_level(), site, common, keys).is_some()
    }
}

/// A call without a receiver has no context to ask for the common values, so its event names the
/// common fields and leaves them empty.
#[cgp_impl(LogToTracing<RECHECK>)]
#[uses(HasCommonLogFields)]
impl<'a, L, const RECHECK: bool> Logger<L, LogEvent<'a>>
where
    L: AsTracingLevel,
{
    fn log(level: L, event: LogEvent<'a>) {
        let common = const { CommonKeys::new(Self::COMMON_LOG_KEYS) };
        record::<RECHECK>(level.tracing_level(), common, &[], event)
    }
}

/// A call with a receiver records the context's common values ahead of its own fields.
#[cgp_impl(LogToTracing<RECHECK>)]
#[uses(HasCommonLogFields)]
impl<'a, L, const RECHECK: bool> LoggerWithContext<L, LogEvent<'a>>
where
    L: AsTracingLevel,
{
    fn log_with_context(&self, level: L, event: LogEvent<'a>) {
        let level = level.tracing_level();
        let common_keys = const { CommonKeys::new(Self::COMMON_LOG_KEYS) };
        self.with_common_log_values(|common| record::<RECHECK>(level, common_keys, common, event))
    }
}
