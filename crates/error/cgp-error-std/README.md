[![Crates.io](https://img.shields.io/crates/v/cgp-error-std.svg)](https://crates.io/crates/cgp-error-std)
[![Docs.rs](https://docs.rs/cgp-error-std/badge.svg)](https://docs.rs/cgp-error-std)
![License](https://img.shields.io/badge/license-Apache_2.0-blue.svg)

# cgp-error-std: a boxed standard error as a context's error type

`cgp-error-std` makes a boxed standard error, `Box<dyn core::error::Error + Send + Sync>`, the
abstract error type of a [Context-Generic Programming (CGP)](https://contextgeneric.dev) context,
and supplies the providers that raise errors into it and add context to it. It depends only on `cgp`
and `alloc`, so it suits a `no_std` context that still wants an open-ended error type.

**[Website](https://contextgeneric.dev/) · [Modular error handling](https://contextgeneric.dev/docs/concepts/modular-error-handling) · [The error components](https://contextgeneric.dev/docs/reference/components/has_error_type)**

The providers go into the wiring under the components their rows name, and the last three rows
are the types they build:

| Item | Wire it to | What it does |
|---|---|---|
| `UseBoxedStdError` | `ErrorTypeProviderComponent` | sets the context's `Error` to `cgp_error_std::Error` |
| `RaiseBoxedStdError` | `ErrorRaiserComponent`, `ErrorWrapperComponent` | boxes a standard error without formatting it, so `downcast_ref` still finds it; wraps a `Display` detail in a `WrapError`; raises the formatted messages of `#[handle_error]` as a `StringError` holding their text, and wraps with their text |
| `DebugBoxedStdError` | `ErrorRaiserComponent`, `ErrorWrapperComponent` | raises any `Debug` value as a `StringError` formatted with `{:?}`, and wraps a `Debug` detail in a `WrapError` |
| `DisplayBoxedStdError` | `ErrorRaiserComponent`, `ErrorWrapperComponent` | raises any `Display` value as a `StringError` formatted with `{}`, and wraps a `Display` detail in a `WrapError` |
| `Error` | — | the boxed error type itself |
| `StringError` | — | a standard error holding only a message |
| `WrapError` | — | a standard error holding a detail message and the error it wraps, returned as its `source` |

A context that raises standard errors and the formatted messages of `#[handle_error]` wires
`RaiseBoxedStdError` to both error components in one line. A `#[handle_error]` function with a
receiver, such as `parse_port` below, raises and wraps through the components with a context, and
`RaiseErrorWithoutContext` and `WrapErrorWithoutContext` forward those calls to `RaiseBoxedStdError`:

```rust
use core::num::ParseIntError;

use cgp::core::error::{
    ErrorRaiserComponent, ErrorRaiserWithContextComponent, ErrorTypeProviderComponent,
    ErrorWrapperComponent, ErrorWrapperWithContextComponent, RaiseErrorWithoutContext,
    WrapErrorWithoutContext,
};
use cgp::prelude::*;
use cgp_error_std::{RaiseBoxedStdError, UseBoxedStdError};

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
        ErrorTypeProviderComponent: UseBoxedStdError,
        [ErrorRaiserComponent, ErrorWrapperComponent]: RaiseBoxedStdError,
        ErrorRaiserWithContextComponent: RaiseErrorWithoutContext,
        ErrorWrapperWithContextComponent: WrapErrorWithoutContext,
    }
}

fn main() {
    let error = App.parse_port("").unwrap_err();
    assert_eq!(format!("{error}"), "no port given");

    let error = App.parse_port("80a").unwrap_err();
    assert_eq!(format!("{error}"), "invalid port \"80a\"");
    assert_eq!(
        format!("{error:#}"),
        "invalid port \"80a\": invalid digit found in string"
    );
}
```

A `WrapError` prints only its detail with `{}`, so a reporter that walks `source()` prints each
message once, while `{:#}` and `{:?}` print the whole chain.

A `String` is not a standard error, so raising one needs `DisplayBoxedStdError` or
`DebugBoxedStdError`, and the debug form prints it with quotes. Routing it there takes
`open ErrorRaiserComponent` and an entry for each source type, and the formatted message then needs
an entry of its own: `@ErrorRaiserComponent.<'a> FormattedArguments<'a>: RaiseBoxedStdError`.

