# cgp-log-slog

`cgp-log-slog` lets a Context-Generic Programming (CGP) context send its log calls to
[`slog`](https://docs.rs/slog). A context picks a logging backend through its wiring, and this crate
provides the one for `slog`, so the same logging code can write to `slog` in one context and to
another library in the next.

The crate is in development against `cgp`'s `v0.9.0` branch and is not yet published.

## Wiring the backend

`slog` passes its loggers around as values rather than keeping one global logger, so a context gives
the backend its logger. A context wires `LogToSlog` as its log filter and as both of its loggers,
the one for calls made with a receiver and the one for calls without, wires `HasSlogLogger` to the
field that holds its `slog` logger, and wires the fields it adds to every call. A context that joins
CGP's `DefaultNamespace` wires the backend and the fields in one entry, through the crate's
aggregate provider `LogToSlogComponents`, which adds no fields by default, and wires the getter
beside it:

```rust
use cgp::core::field::impls::UseField;
use cgp::prelude::*;
use cgp_log_slog::{LogToSlogComponents, SlogLoggerGetterComponent};

#[derive(HasField)]
pub struct App {
    pub name: String,
    pub slog_logger: slog::Logger,
}

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.core.log: LogToSlogComponents,
        @cgp.log.slog.SlogLoggerGetterComponent: UseField<Symbol!("slog_logger")>,
    }
}

#[cgp_fn]
#[handle_log]
fn greet(&self, #[implicit] name: &str) {
    log_info!(user_id = 42u64; "Hello, {name}!");
}

let app = App {
    name: "Ada".to_owned(),
    slog_logger: slog::Logger::root(slog::Discard, slog::o!()),
};
app.greet();
```

`LogToSlogComponents<Fields>` takes the provider of the common fields as its parameter, such as a
provider of the context's own that adds a request ID to every call. A context that needs
`LogToSlog<true>` wires the backend by its paths instead, as
`@cgp.core.log.[logger, filter]: LogToSlog<true>` beside `@cgp.core.log.fields: NoCommonLogFields`.
A context that removes a level wires by its paths too, but forwards only the logger whole, as
`@cgp.core.log.logger: LogToSlog`, and wires the filter per level under
`@cgp.core.log.filter.LogFilterComponent`, with the removed level's entry on `IgnoreLog`. The
aggregate provider and `@cgp.core.log.filter` would each fail with `E0119` beside those per-level
entries.

Each call reaches the context's logger as a record with the call's level, target as the record's
tag, module path, file, line, and message, and with its fields as the record's key-values: the
context's common fields first, then the call's own. Numbers, booleans, strings, and errors keep their
types, an absent `LogOption` leaves its key out, and every other value is recorded as text.

Fields can also hold a `String` or a `Box`. `cgp` supports those only with its `alloc` feature,
which is off by default so that `cgp` can run without an allocator. This crate turns the feature
on, so a project that uses it needs no setting of its own.

A function without a receiver has no context value to read a logger from, so it logs to the logger
that the context's `HasGlobalSlogLogger` gives. Only a context whose functions without a receiver log
through `LogToSlog` needs to wire it.

## Filtering

The logging macros ask the filter before they evaluate a call's fields, but the filter has no
context value and so cannot reach the context's logger. It checks only `slog`'s compile-time
maximum level, as `slog`'s own macros do, which without `slog`'s level features is DEBUG in a debug
build and INFO in a release build. The logger's drains filter each record afterwards, so a call that
a drain drops has already evaluated its fields and format arguments, as it has under `slog`'s own
macros.

`LogToSlog`'s logger trusts the filter's answer. A context that wires the filter to another provider,
or that calls the logger directly, wires `LogToSlog<true>` instead, whose logger repeats the
compile-time check and asks the logger's `is_enabled` before it builds the record.
