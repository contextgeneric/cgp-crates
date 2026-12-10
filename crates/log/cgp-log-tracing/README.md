# cgp-log-tracing

`cgp-log-tracing` lets a Context-Generic Programming (CGP) context send its log calls to
[`tracing`](https://docs.rs/tracing). A context picks a logging backend through its wiring, and this
crate provides the one for `tracing`, so the same logging code can write to `tracing` in one context
and to another library in the next.

The crate is in development against `cgp`'s `v0.9.0` branch and is not yet published.
