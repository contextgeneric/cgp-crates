//! Each backend's aggregate provider, `UseAnyhowError`, `UseEyreError`, and `UseBoxedStdError`,
//! serves every error component under `@cgp.core.error`. A context in `DefaultNamespace` wires it
//! with one path entry, and a context outside the namespace names it under each bare key. Both
//! contexts raise and wrap from `#[handle_error]` functions with and without a receiver.
//!
//! See cgp-knowledge-base/projects/error/guides/choosing-a-backend.md.

use core::fmt::Display;
use std::io;

use cgp::core::error::{
    ErrorRaiserComponent, ErrorRaiserWithContextComponent, ErrorTypeProviderComponent,
    ErrorWrapperComponent, ErrorWrapperWithContextComponent,
};
use cgp::prelude::*;

/// Raises an `io::Error` and wraps it with a message, through the components with a context.
#[cgp_fn]
#[handle_error]
pub fn save(&self, port: u16) -> Result<(), Error> {
    Err::<(), _>(io::Error::other("disk full"))
        .raise_and_wrap_error::<io::Error>("while saving {port}")
}

/// Raises a formatted message, through the components with a context.
#[cgp_fn]
#[handle_error]
pub fn reject(&self, port: u16) -> Result<(), Error> {
    Err(raise_error!("port {port} is taken"))
}

/// `save` without a receiver, which raises and wraps through `CanRaiseError` and `CanWrapError`.
#[cgp_fn]
#[handle_error]
pub fn save_without_context(port: u16) -> Result<(), Error> {
    Err::<(), _>(io::Error::other("disk full"))
        .raise_and_wrap_error::<io::Error>("while saving {port}")
}

/// `reject` without a receiver, which raises through `CanRaiseError`.
#[cgp_fn]
#[handle_error]
pub fn reject_without_context(port: u16) -> Result<(), Error> {
    Err(raise_error!("port {port} is taken"))
}

macro_rules! aggregate_apps {
    ($backend:ident, $aggregate:ty) => {
        pub mod $backend {
            use super::*;

            /// Wires the aggregate by the one path entry that the READMEs recommend.
            pub struct NamespacedApp;

            delegate_components! {
                NamespacedApp {
                    namespace DefaultNamespace;

                    @cgp.core.error: $aggregate,
                }
            }

            /// Names the aggregate under each bare key, as a context outside a namespace does.
            pub struct BareApp;

            delegate_components! {
                BareApp {
                    [
                        ErrorTypeProviderComponent,
                        ErrorRaiserComponent,
                        ErrorWrapperComponent,
                        ErrorRaiserWithContextComponent,
                        ErrorWrapperWithContextComponent,
                    ]: $aggregate,
                }
            }

            check_components! {
                NamespacedApp {
                    [ErrorRaiserComponent, ErrorRaiserWithContextComponent]: [
                        io::Error,
                        FormattedArguments<'static>,
                    ],
                    [ErrorWrapperComponent, ErrorWrapperWithContextComponent]:
                        FormattedArguments<'static>,
                }
            }

            check_components! {
                #[check_trait(CheckBareApp)]
                BareApp {
                    [ErrorRaiserComponent, ErrorRaiserWithContextComponent]: [
                        io::Error,
                        FormattedArguments<'static>,
                    ],
                    [ErrorWrapperComponent, ErrorWrapperWithContextComponent]:
                        FormattedArguments<'static>,
                }
            }
        }
    };
}

aggregate_apps!(anyhow, cgp_error_anyhow::UseAnyhowError);
aggregate_apps!(eyre, cgp_error_eyre::UseEyreError);
aggregate_apps!(std_error, cgp_error_std::UseBoxedStdError);

/// Checks one context's four functions against the messages their bodies build.
fn check_aggregate<App>(app: &App, label: &str)
where
    App: Save + Reject + SaveWithoutContext + RejectWithoutContext,
    App::Error: Display,
{
    let with_context = app.save(8080).unwrap_err();
    let without_context = App::save_without_context(8080).unwrap_err();
    for (error, receiver) in [(with_context, "with"), (without_context, "without")] {
        assert_eq!(
            format!("{error}"),
            "while saving 8080",
            "{label}, save {receiver} a receiver: the message is the outermost text",
        );
        assert_eq!(
            format!("{error:#}"),
            "while saving 8080: disk full",
            "{label}, save {receiver} a receiver: the raised io::Error follows the message",
        );
    }

    let with_context = app.reject(8080).unwrap_err();
    let without_context = App::reject_without_context(8080).unwrap_err();
    for (error, receiver) in [(with_context, "with"), (without_context, "without")] {
        assert_eq!(
            format!("{error:#}"),
            "port 8080 is taken",
            "{label}, reject {receiver} a receiver: the message alone",
        );
    }
}

// Property: for every backend B in {anyhow, eyre, std} and both wirings of B's aggregate, the
//   path entry `@cgp.core.error` and every bare key, a `#[handle_error]` function raises and
//   wraps through B's standard-error provider whether or not it has a receiver: a wrapped
//   `io::Error` prints the message, then the source with `{:#}`, and a raised message prints its
//   text alone.
// Relies on: the standard-error providers' results, which `formatted_messages.rs` and each
//   backend's own tests pin, and the forwarding of `RaiseErrorWithoutContext` and
//   `WrapErrorWithoutContext`, which `cgp`'s `error_handling/without_context.rs` pins.
// Reaches: the functions with a receiver call `CanRaiseErrorWithContext` and
//   `CanWrapErrorWithContext`, which the aggregate's raiser serves only through its own two
//   forwarding entries, and the functions without one call the plain traits, which it implements.
#[test]
fn test_aggregates_serve_every_error_component() {
    check_aggregate(&anyhow::NamespacedApp, "anyhow, namespace path");
    check_aggregate(&anyhow::BareApp, "anyhow, bare keys");
    check_aggregate(&eyre::NamespacedApp, "eyre, namespace path");
    check_aggregate(&eyre::BareApp, "eyre, bare keys");
    check_aggregate(&std_error::NamespacedApp, "std, namespace path");
    check_aggregate(&std_error::BareApp, "std, bare keys");
}
