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
| `UseEyreError` | `@cgp.core.error`, or each error component | the aggregate of the next two rows: `UseEyreErrorType` as the error type, and `RaiseEyreError` as the raiser and the wrapper |
| `UseEyreErrorType` | `ErrorTypeProviderComponent` | sets the context's `Error` to `eyre::Report` |
| `RaiseEyreError` | the raiser and wrapper keys, with a context and without one | raises a standard error without formatting it, so `downcast_ref` still finds it; wraps a `Display + Send + Sync + 'static` detail with `wrap_err`; raises and wraps the formatted messages of `#[handle_error]` as their text |
| `DebugEyreError` | the raiser and wrapper keys, with a context and without one | raises or wraps any `Debug` value as a message formatted with `{:?}` |
| `DisplayEyreError` | the raiser and wrapper keys, with a context and without one | raises or wraps any `Display` value as a message formatted with `{}` |

The raisers and wrappers go under `ErrorRaiserComponent` and `ErrorWrapperComponent`, and under
`ErrorRaiserWithContextComponent` and `ErrorWrapperWithContextComponent`, which a `#[handle_error]`
function with a receiver calls. Under the two keys with a context, a provider hands the call to the
raiser or wrapper that the context wires under the plain key. The plain keys therefore need their
providers too, and those decide how the error is built.

A context in `DefaultNamespace` wires every error component to `UseEyreError` in one entry. Its
`#[handle_error]` functions then raise standard errors and formatted messages, and wrap them,
through `RaiseEyreError`, whether or not they take a receiver:

```rust
use core::num::ParseIntError;

use cgp::prelude::*;
use cgp_error_eyre::UseEyreError;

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
        namespace DefaultNamespace;

        @cgp.core.error: UseEyreError,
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

A context outside a namespace names `UseEyreError` under each error component's key instead, as
`ErrorTypeProviderComponent: UseEyreError`.

A `String` is not a standard error, so raising one needs `DisplayEyreError` or `DebugEyreError`, and
the debug form prints it with quotes. Routing it there takes `open ErrorRaiserComponent` and an
entry for each source type, the formatted message included. Such a context names `UseEyreError` only
under the keys it does not route per type. `UseEyreError` then still sets the error type and
forwards the calls of a function with a receiver to the context's own raiser and wrapper:

```rust
use cgp::core::error::{
    ErrorRaiserComponent, ErrorRaiserWithContextComponent, ErrorTypeProviderComponent,
    ErrorWrapperComponent, ErrorWrapperWithContextComponent,
};
use cgp::prelude::*;
use cgp_error_eyre::{DisplayEyreError, RaiseEyreError, UseEyreError};

pub struct App;

delegate_components! {
    App {
        open ErrorRaiserComponent;

        [
            ErrorTypeProviderComponent,
            ErrorRaiserWithContextComponent,
            ErrorWrapperWithContextComponent,
        ]: UseEyreError,
        @ErrorRaiserComponent.std::io::Error: RaiseEyreError,
        @ErrorRaiserComponent.String: DisplayEyreError,
        @ErrorRaiserComponent.<'a> FormattedArguments<'a>: RaiseEyreError,
        ErrorWrapperComponent: RaiseEyreError,
    }
}

check_components! {
    App {
        ErrorRaiserWithContextComponent: [std::io::Error, String, FormattedArguments<'static>],
        ErrorWrapperWithContextComponent: FormattedArguments<'static>,
    }
}
```

A context in `DefaultNamespace` writes the raiser and wrapper entries below `@cgp.core.error.raiser`
or `@cgp.core.error.wrapper`, such as
`@cgp.core.error.raiser.ErrorRaiserComponent.String: DisplayEyreError`. Where one provider serves a
whole role, an entry on that path alone is enough, as in `@cgp.core.error.wrapper: RaiseEyreError`.
Such a context leaves out `@cgp.core.error: UseEyreError`, since that entry overlaps every path that
begins with it and fails with `E0119`.

The crate enables eyre's `auto-install` feature, so eyre's default report handler is installed the
first time a report is built. To use another handler, such as `color-eyre`, install it with
`eyre::set_hook` before the first error is raised, since once a report exists, `set_hook` returns an
error. The crate also enables eyre's `track-caller` feature. CGP's `raise_error` and
`raise_error_with_context` are `#[track_caller]`, so a report's `Location:` names the line that
raised the error, such as the line of a magic method in a `#[handle_error]` function. eyre requires
`std`, so this crate does too.

The crate re-exports `eyre::Error`, eyre's alias for `Report`, as `cgp_error_eyre::Error`.

