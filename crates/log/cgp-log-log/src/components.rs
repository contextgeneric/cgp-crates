//! `LogToLogComponents`, the aggregate provider that serves all of `@cgp.core.log` through
//! `LogToLog`.

use core::marker::PhantomData;

use cgp::core::log_extra::NoCommonLogFields;
use cgp::prelude::*;

use crate::LogToLog;

/// The aggregate provider that serves all of `@cgp.core.log` for a context in `DefaultNamespace`,
/// wired in one entry as `@cgp.core.log: LogToLogComponents`. It routes the log filter and both
/// loggers to `LogToLog` with its default `RECHECK`, and the common fields to `Fields`,
/// `NoCommonLogFields` by default.
///
/// A context that needs `LogToLog<true>`, or that wires a level's filter separately, wires the
/// backend by its paths instead, since an entry under `@cgp.core.log` beside this one conflicts
/// with it.
pub struct LogToLogComponents<Fields = NoCommonLogFields>(PhantomData<Fields>);

delegate_components! {
    <Fields> LogToLogComponents<Fields> {
        namespace DefaultNamespace;

        @cgp.core.log.[logger, filter]: LogToLog,
        @cgp.core.log.fields: Fields,
    }
}
