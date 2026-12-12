[![Crates.io](https://img.shields.io/crates/v/cgp-error-eyre.svg)](https://crates.io/crates/cgp-error-eyre)
[![Docs.rs](https://docs.rs/cgp-error-eyre/badge.svg)](https://docs.rs/cgp-error-eyre)
![License](https://img.shields.io/badge/license-Apache_2.0-blue.svg)

# cgp-error-eyre: eyre as a context's error type

`cgp-error-eyre` makes [`eyre::Report`](https://docs.rs/eyre) the abstract error type of a
[Context-Generic Programming (CGP)](https://contextgeneric.dev) context, and supplies the providers
that raise errors into it and add context to it. Code written against `HasErrorType`,
`CanRaiseError`, and `CanWrapError` stays generic, and only the context's wiring names eyre.

**[Website](https://contextgeneric.dev/) · [Modular error handling](https://contextgeneric.dev/docs/concepts/modular-error-handling) · [The error components](https://contextgeneric.dev/docs/reference/components/has_error_type)**

Each provider goes into the wiring under the components its row names:

| Provider | Wire it to | What it does |
|---|---|---|
| `UseEyreError` | `ErrorTypeProviderComponent` | sets the context's `Error` to `eyre::Report` |
| `RaiseEyreError` | `ErrorRaiserComponent`, `ErrorWrapperComponent` | raises a standard error without formatting it, so `downcast_ref` still finds it; wraps a `Display + Send + Sync + 'static` detail with `wrap_err`; raises and wraps the formatted messages of `#[handle_error]` as their text |
| `DebugEyreError` | `ErrorRaiserComponent`, `ErrorWrapperComponent` | raises or wraps any `Debug` value as a message formatted with `{:?}` |
| `DisplayEyreError` | `ErrorRaiserComponent`, `ErrorWrapperComponent` | raises or wraps any `Display` value as a message formatted with `{}` |

A context that raises standard errors and the formatted messages of `#[handle_error]` wires
`RaiseEyreError` to both error components in one line. A `#[handle_error]` function with a
receiver, such as `parse_port` below, raises and wraps through the components with a context, and
`RaiseErrorWithoutContext` and `WrapErrorWithoutContext` forward those calls to `RaiseEyreError`:

```rust
use core::num::ParseIntError;

use cgp::core::error::{
    ErrorRaiserComponent, ErrorRaiserWithContextComponent, ErrorTypeProviderComponent,
    ErrorWrapperComponent, ErrorWrapperWithContextComponent, RaiseErrorWithoutContext,
    WrapErrorWithoutContext,
};
use cgp::prelude::*;
use cgp_error_eyre::{RaiseEyreError, UseEyreError};

#[cgp_fn]
#[handle_error]
fn parse_port(&self, raw: &str) -> Result<u16, Error> {
    if raw.is_empty() {
        return Err(raise_error!("no port given"));
    }
    raw.parse::<u16>()
        .raise_and_wrap_error::<ParseIntError>("invalid port {raw:?}")
}

pub struct App;

delegate_components! {
    App {
        ErrorTypeProviderComponent: UseEyreError,
        [ErrorRaiserComponent, ErrorWrapperComponent]: RaiseEyreError,
        ErrorRaiserWithContextComponent: RaiseErrorWithoutContext,
        ErrorWrapperWithContextComponent: WrapErrorWithoutContext,
    }
}

fn main() {
    let error = App.parse_port("").unwrap_err();
    assert_eq!(format!("{error}"), "no port given");

    let error = App.parse_port("80a").unwrap_err();
    assert_eq!(
        format!("{error:#}"),
        "invalid port \"80a\": invalid digit found in string"
    );
}
```

A `String` is not a standard error, so raising one needs `DisplayEyreError` or `DebugEyreError`, and
the debug form prints it with quotes. Routing it there takes `open ErrorRaiserComponent` and an
entry for each source type, and the formatted message then needs an entry of its own:
`@ErrorRaiserComponent.<'a> FormattedArguments<'a>: RaiseEyreError`.

The crate enables eyre's `auto-install` feature, so eyre's default report handler is installed the
first time a report is built. To use another handler, such as `color-eyre`, install it with
`eyre::set_hook` before the first error is raised, since once a report exists, `set_hook` returns an
error. The crate also enables eyre's `track-caller` feature, and CGP's `raise_error` is
`#[track_caller]`, so a report's `Location:` names the line that called `raise_error`. eyre requires
`std`, so this crate does too.

The crate re-exports `eyre::Error`, eyre's alias for `Report`, as `cgp_error_eyre::Error`.

