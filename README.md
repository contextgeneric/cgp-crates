# Standalone crates for Context-Generic Programming (CGP)

[![Apache 2.0 Licensed](https://img.shields.io/badge/license-Apache_2.0-blue.svg)](https://github.com/contextgeneric/cgp-crates/blob/main/LICENSE)
[![Tests](https://github.com/contextgeneric/cgp-crates/actions/workflows/tests.yml/badge.svg)](https://github.com/contextgeneric/cgp-crates/actions/workflows/tests.yml)

This repository holds crates that build on
[Context-Generic Programming (CGP)](https://contextgeneric.dev) without being part of the `cgp` crate
itself. Each one connects a CGP component to an outside library, so a project takes only the crates
for the libraries it uses, and the `cgp` crate stays free of their dependencies.

The crates are grouped by family, each in a directory of its own under `crates/`:

- **Logging backends** in `crates/log/`: `cgp-log-tracing` sends a context's log calls to
  [`tracing`](https://docs.rs/tracing), `cgp-log-log` to [`log`](https://docs.rs/log), and
  `cgp-log-slog` to [`slog`](https://docs.rs/slog).

End-to-end tests, which run a crate under its library's real implementations, sit in unpublished
crates under `crates/tests/`: `cgp-log-tracing-tests` runs the `tracing` backend under
`tracing-subscriber`'s `EnvFilter` and `fmt`, `cgp-log-log-tests` runs the `log` backend under
`env_logger`, and `cgp-log-slog-tests` runs the `slog` backend under `slog-term`.

The crates are in development against `cgp`'s `v0.9.0` branch, and they will be published after
`cgp` 0.9.0 is released.

## Development

The repository is one Cargo workspace, and its checks are the commands that
[the CI workflow](.github/workflows/tests.yml) runs:

```bash
cargo +nightly-2026-11-16 fmt --all -- --check
cargo clippy --workspace --all-features --all-targets -- -D warnings
cargo test --workspace --all-features
for crate in cgp-log-tracing cgp-log-log cgp-log-slog; do
  cargo check -p "$crate" --all-targets --all-features
done
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --workspace --all-features
cargo +1.89 check --workspace --all-features
```

## License

The crates are licensed under the [Apache License, Version 2.0](LICENSE).
