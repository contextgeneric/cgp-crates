# cgp-log-log

`cgp-log-log` lets a Context-Generic Programming (CGP) context send its log calls to the
[`log`](https://docs.rs/log) crate. A context picks a logging backend through its wiring, and this
crate provides the one for `log`, so the same logging code can write to `log` in one context and to
another library in the next.

The crate is in development against `cgp`'s `v0.9.0` branch and is not yet published.

## Wiring the backend

A context wires `LogToLog` as its log filter and as both of its loggers, the one for calls made
with a receiver and the one for calls without, and wires the fields it adds to every call. A context
that joins CGP's `DefaultNamespace` wires all of these in one entry, through the crate's aggregate
provider `LogToLogComponents`, which adds no fields by default:

```rust
use cgp::prelude::*;
use cgp_log_log::LogToLogComponents;

#[derive(HasField)]
pub struct App {
    pub name: String,
}

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.core.log: LogToLogComponents,
    }
}

#[cgp_fn]
#[handle_log]
fn greet(&self, #[implicit] name: &str) {
    log_info!(user_id = 42u64; "Hello, {name}!");
}

App { name: "Ada".to_owned() }.greet();
```

`LogToLogComponents<Fields>` takes the provider of the common fields as its parameter, such as a
provider of the context's own that adds a request ID to every call. A context that needs
`LogToLog<true>` wires the backend by its paths instead, as
`@cgp.core.log.[logger, filter]: LogToLog<true>` beside `@cgp.core.log.fields: NoCommonLogFields`. A
context that removes a level wires by its paths too, but forwards only the logger whole, as
`@cgp.core.log.logger: LogToLog`, and wires the filter per level under
`@cgp.core.log.filter.LogFilterComponent`, with the removed level's entry on `IgnoreLog`. The
aggregate provider and `@cgp.core.log.filter` would each fail with `E0119` beside those per-level
entries.

Each call that the global logger admits reaches it as a record with the call's level, target,
module path, file, line, and message, and with its fields as the record's key-values: the context's
common fields first, then the call's own. Numbers, booleans, strings, and errors keep their types,
an absent `LogOption` leaves its key out, and every other value is recorded as text.

Fields can also hold a `String` or a `Box`. `cgp` supports those only with its `alloc` feature,
which is off by default so that `cgp` can run without an allocator. This crate turns the feature
on, so a project that uses it needs no setting of its own.

## Filtering

A filtered call evaluates none of its fields or format arguments, because the logging macros ask the
filter before they build the record. `LogToLog`'s filter checks `log`'s maximum levels and then asks
the global logger's `enabled`, as `log`'s `log_enabled!` macro does, so a logger that drops a call by
its target, as `env_logger` can, stops it before its fields are evaluated.

`LogToLog`'s logger trusts the filter's answer. A context that wires the filter to another provider,
or that calls the logger directly, wires `LogToLog<true>` instead, whose logger repeats `log`'s level
checks before it builds the record. The logger then filters the record it receives in either case.
