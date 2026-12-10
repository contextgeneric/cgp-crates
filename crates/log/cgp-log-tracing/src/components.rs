//! `LogToTracingComponents`, the aggregate provider that serves all of `@cgp.core.log` through
//! `LogToTracing`.

use core::marker::PhantomData;

use cgp::core::log::NoCommonLogFields;
use cgp::prelude::*;

use crate::LogToTracing;

/// The aggregate provider that a context in `DefaultNamespace` wires at `@cgp.core.log` alone, as
/// `@cgp.core.log: LogToTracingComponents`. It serves the log filter and both loggers through
/// `LogToTracing` with its default `RECHECK`, and the common fields through `Fields`,
/// `NoCommonLogFields` by default.
///
/// A context that needs `LogToTracing<true>`, or that wires a level's filter apart, wires the
/// backend by its paths instead: an entry under `@cgp.core.log` beside this one conflicts with it.
pub struct LogToTracingComponents<Fields = NoCommonLogFields>(PhantomData<Fields>);

delegate_components! {
    <Fields> LogToTracingComponents<Fields> {
        namespace DefaultNamespace;

        @cgp.core.log.[logger, filter]: LogToTracing,
        @cgp.core.log.fields: Fields,
    }
}
