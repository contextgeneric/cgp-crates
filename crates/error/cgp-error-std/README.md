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
| `UseBoxedStdError` | `@cgp.core.error`, or each error component | the aggregate of the next two rows: `UseBoxedStdErrorType` as the error type, and `RaiseBoxedStdError` as the raiser and the wrapper |
| `UseBoxedStdErrorType` | `ErrorTypeProviderComponent` | sets the context's `Error` to `cgp_error_std::Error` |
| `RaiseBoxedStdError` | the raiser and wrapper keys, with a context and without one | boxes a standard error without formatting it, so `downcast_ref` still finds it; wraps a `Display` detail in a `WrapError`; raises the formatted messages of `#[handle_error]` as a `StringError` holding their text, and wraps with their text |
| `DebugBoxedStdError` | the raiser and wrapper keys, with a context and without one | raises any `Debug` value as a `StringError` formatted with `{:?}`, and wraps a `Debug` detail in a `WrapError` |
| `DisplayBoxedStdError` | the raiser and wrapper keys, with a context and without one | raises any `Display` value as a `StringError` formatted with `{}`, and wraps a `Display` detail in a `WrapError` |
| `Error` | — | the boxed error type itself |
| `StringError` | — | a standard error holding only a message |
| `WrapError` | — | a standard error holding a detail message and the error it wraps, returned as its `source` |

The raisers and wrappers go under `ErrorRaiserComponent` and `ErrorWrapperComponent`, and under
`ErrorRaiserWithContextComponent` and `ErrorWrapperWithContextComponent`, which a `#[handle_error]`
function with a receiver calls. Under the two keys with a context, a provider hands the call to the
raiser or wrapper that the context wires under the plain key. The plain keys therefore need their
providers too, and those decide how the error is built.

A context in `DefaultNamespace` wires every error component to `UseBoxedStdError` in one entry. Its
`#[handle_error]` functions then raise standard errors and formatted messages, and wrap them,
through `RaiseBoxedStdError`, whether or not they take a receiver:

```rust
use core::num::ParseIntError;

use cgp::prelude::*;
use cgp_error_std::UseBoxedStdError;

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

        @cgp.core.error: UseBoxedStdError,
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

A context outside a namespace names `UseBoxedStdError` under each error component's key instead, as
`ErrorTypeProviderComponent: UseBoxedStdError`.

A `String` is not a standard error, so raising one needs `DisplayBoxedStdError` or
`DebugBoxedStdError`, and the debug form prints it with quotes. Routing it there takes
`open ErrorRaiserComponent` and an entry for each source type, the formatted message included. Such
a context names `UseBoxedStdError` only under the keys it does not route per type.
`UseBoxedStdError` then still sets the error type and forwards the calls of a function with a
receiver to the context's own raiser and wrapper:

```rust
use cgp::core::error::{
    ErrorRaiserComponent, ErrorRaiserWithContextComponent, ErrorTypeProviderComponent,
    ErrorWrapperComponent, ErrorWrapperWithContextComponent,
};
use cgp::prelude::*;
use cgp_error_std::{DisplayBoxedStdError, RaiseBoxedStdError, UseBoxedStdError};

pub struct App;

delegate_components! {
    App {
        open ErrorRaiserComponent;

        [
            ErrorTypeProviderComponent,
            ErrorRaiserWithContextComponent,
            ErrorWrapperWithContextComponent,
        ]: UseBoxedStdError,
        @ErrorRaiserComponent.std::io::Error: RaiseBoxedStdError,
        @ErrorRaiserComponent.String: DisplayBoxedStdError,
        @ErrorRaiserComponent.<'a> FormattedArguments<'a>: RaiseBoxedStdError,
        ErrorWrapperComponent: RaiseBoxedStdError,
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
`@cgp.core.error.raiser.ErrorRaiserComponent.String: DisplayBoxedStdError`. Where one provider
serves a whole role, an entry on that path alone is enough, as in
`@cgp.core.error.wrapper: RaiseBoxedStdError`. Such a context leaves out
`@cgp.core.error: UseBoxedStdError`, since that entry overlaps every path that begins with it and
fails with `E0119`.

