//! `LogToSlogComponents`, the aggregate provider that serves all of `@cgp.core.log` through
//! `LogToSlog`.

use core::marker::PhantomData;

use cgp::core::log_extra::NoCommonLogFields;
use cgp::prelude::*;

use crate::LogToSlog;

/// The aggregate provider that serves all of `@cgp.core.log` for a context in `DefaultNamespace`,
/// wired in one entry as `@cgp.core.log: LogToSlogComponents`. It routes the log filter and both
/// loggers to `LogToSlog` with its default `RECHECK`, and the common fields to `Fields`,
/// `NoCommonLogFields` by default.
///
/// A context that needs `LogToSlog<true>`, or that wires a level's filter separately, wires the
/// backend by its paths instead, since an entry under `@cgp.core.log` beside this one conflicts
/// with it.
///
/// It leaves out `cgp-log-slog`'s getters at `@cgp.log.slog`, which read the context's own loggers,
/// so a context wires `HasSlogLogger` beside it, and `HasGlobalSlogLogger` as well when its
/// functions without a receiver log.
pub struct LogToSlogComponents<Fields = NoCommonLogFields>(PhantomData<Fields>);

delegate_components! {
    <Fields> LogToSlogComponents<Fields> {
        namespace DefaultNamespace;

        @cgp.core.log.[logger, filter]: LogToSlog,
        @cgp.core.log.fields: Fields,
    }
}
