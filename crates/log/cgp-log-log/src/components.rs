//! `LogToLogComponents`, the aggregate provider that serves all of `@cgp.core.log` through
//! `LogToLog`.

use core::marker::PhantomData;

use cgp::core::log::NoCommonLogFields;
use cgp::prelude::*;

use crate::LogToLog;

/// The aggregate provider that a context in `DefaultNamespace` wires at `@cgp.core.log` alone, as
/// `@cgp.core.log: LogToLogComponents`. It serves the log filter and both loggers through
/// `LogToLog` with its default `RECHECK`, and the common fields through `Fields`, which adds no
/// field by default.
///
/// A context that needs `LogToLog<true>`, or that wires a level's filter apart, wires the backend
/// by its paths instead: an entry under `@cgp.core.log` beside this one conflicts with it.
pub struct LogToLogComponents<Fields = NoCommonLogFields>(PhantomData<Fields>);

delegate_components! {
    <Fields> LogToLogComponents<Fields> {
        namespace DefaultNamespace;

        @cgp.core.log.[logger, filter]: LogToLog,
        @cgp.core.log.fields: Fields,
    }
}
