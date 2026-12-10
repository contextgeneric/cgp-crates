# cgp-log-tracing

`cgp-log-tracing` lets a Context-Generic Programming (CGP) context send its log calls to
[`tracing`](https://docs.rs/tracing). A context picks a logging backend through its wiring, and this
crate provides the one for `tracing`, so the same logging code can write to `tracing` in one context
and to another library in the next.

The crate is in development against `cgp`'s `v0.9.0` branch and is not yet published.

## Wiring the backend

A context wires `LogToTracing` as its log filter and as both of its loggers, the one for calls made
with a receiver and the one for calls without, and wires the fields it adds to every call. A context
that joins CGP's `DefaultNamespace` wires all of these in one entry, through the crate's aggregate
provider `LogToTracingComponents`, which adds no fields by default:

```rust
use cgp::prelude::*;
use cgp_log_tracing::LogToTracingComponents;

#[derive(HasField)]
pub struct App {
    pub name: String,
}

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.core.log: LogToTracingComponents,
    }
}

#[cgp_fn]
#[handle_log]
fn greet(&self, #[implicit] name: &str) {
    log_info!(user_id = 42u64; "Hello, {name}!");
}

App { name: "Ada".to_owned() }.greet();
```

`LogToTracingComponents<Fields>` takes the provider of the common fields as its parameter, such as a
provider of the context's own that adds a request ID to every call. A context that needs
`LogToTracing<true>` wires the backend by its paths instead, as
`@cgp.core.log.[logger, filter]: LogToTracing<true>` beside
`@cgp.core.log.fields: NoCommonLogFields`. A context that removes a level wires by its paths too,
but forwards only the logger whole, as `@cgp.core.log.logger: LogToTracing`, and wires the filter
per level under `@cgp.core.log.filter.LogFilterComponent`, with the removed level's entry on
`IgnoreLog`. The aggregate provider and `@cgp.core.log.filter` would each fail with `E0119` beside
those per-level entries.

Each call that the current `tracing` subscriber admits reaches it as an event with the call's level,
target, file, line, and message, and with its fields: the context's common fields first, then the
call's own. Numbers, booleans, strings, and errors keep their types, an absent `LogOption` leaves
its field without a value, and every other value is recorded as text.

Fields can also hold a `String` or a `Box`. `cgp` supports those only with its `alloc` feature,
which is off by default so that `cgp` can run without an allocator. This crate turns the feature
on, so a project that uses it needs no setting of its own.

## What the backend keeps from `tracing`

`tracing`'s own macros give each call a static callsite, which subscribers use to filter and to cache
their decisions. The backend builds the same callsite for each log call, once per level and set of
common fields, and registers it with `tracing`. A subscriber can therefore filter the calls by
target, level, and field name, as `tracing-subscriber`'s `EnvFilter` does, and a call that every
subscriber rejects stops after a lookup of its callsite and a read of the decision cached there.

A filtered call evaluates none of its fields or format arguments, because the logging macros ask
the filter before they build the event. `LogToTracing`'s logger trusts that answer. A context that
wires the filter to another provider, or that calls the logger directly, wires `LogToTracing<true>`
instead, whose logger repeats `tracing`'s checks before it records the event.

The callsites live for the rest of the program, one set for each log call and each set of common
fields that reaches it.
