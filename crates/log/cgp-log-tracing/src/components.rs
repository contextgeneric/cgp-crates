//! `LogToTracingComponents`, the aggregate provider that serves all of `@cgp.core.log` through
//! `LogToTracing`.

use core::marker::PhantomData;

use cgp::core::log_extra::NoCommonLogFields;
use cgp::prelude::*;

use crate::LogToTracing;

/// The aggregate provider that serves all of `@cgp.core.log` for a context in `DefaultNamespace`,
/// wired in one entry as `@cgp.core.log: LogToTracingComponents`. It routes the log filter and both
/// loggers to `LogToTracing` with its default `RECHECK`, and the common fields to `Fields`,
/// `NoCommonLogFields` by default.
///
/// A context that needs `LogToTracing<true>`, or that wires a level's filter separately, wires the
/// backend by its paths instead, since an entry under `@cgp.core.log` beside this one conflicts
/// with it.
pub struct LogToTracingComponents<Fields = NoCommonLogFields>(PhantomData<Fields>);

delegate_components! {
    <Fields> LogToTracingComponents<Fields> {
        namespace DefaultNamespace;

        @cgp.core.log.[logger, filter]: LogToTracing,
        @cgp.core.log.fields: Fields,
    }
}
