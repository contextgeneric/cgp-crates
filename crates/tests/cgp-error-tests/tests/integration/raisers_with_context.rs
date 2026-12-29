//! Each raiser and wrapper of a backend serves the component with a context too, so a context names
//! one provider under the four keys that raise and wrap. A call made with a receiver then gives
//! what the same call without one gives.
//!
//! See cgp-knowledge-base/projects/error/architecture.md.

use core::fmt::Display;
use std::io;

use cgp::core::error::{
    ErrorRaiserComponent, ErrorRaiserWithContextComponent, ErrorTypeProviderComponent,
    ErrorWrapperComponent, ErrorWrapperWithContextComponent,
};
use cgp::prelude::*;

macro_rules! provider_app {
    ($app:ident, $error_type:ty, $provider:ty) => {
        pub struct $app;

        delegate_components! {
            $app {
                ErrorTypeProviderComponent: $error_type,
                [
                    ErrorRaiserComponent,
                    ErrorWrapperComponent,
                    ErrorRaiserWithContextComponent,
                    ErrorWrapperWithContextComponent,
                ]: $provider,
            }
        }
    };
}

pub mod anyhow {
    use cgp_error_anyhow::{
        DebugAnyhowError, DisplayAnyhowError, RaiseAnyhowError, UseAnyhowErrorType,
    };

    use super::*;

    provider_app!(RaiseApp, UseAnyhowErrorType, RaiseAnyhowError);
    provider_app!(DebugApp, UseAnyhowErrorType, DebugAnyhowError);
    provider_app!(DisplayApp, UseAnyhowErrorType, DisplayAnyhowError);
}

pub mod eyre {
    use cgp_error_eyre::{DebugEyreError, DisplayEyreError, RaiseEyreError, UseEyreErrorType};

    use super::*;

    provider_app!(RaiseApp, UseEyreErrorType, RaiseEyreError);
    provider_app!(DebugApp, UseEyreErrorType, DebugEyreError);
    provider_app!(DisplayApp, UseEyreErrorType, DisplayEyreError);
}

pub mod std_error {
    use cgp_error_std::{
        DebugBoxedStdError, DisplayBoxedStdError, RaiseBoxedStdError, UseBoxedStdErrorType,
    };

    use super::*;

    provider_app!(RaiseApp, UseBoxedStdErrorType, RaiseBoxedStdError);
    provider_app!(DebugApp, UseBoxedStdErrorType, DebugBoxedStdError);
    provider_app!(DisplayApp, UseBoxedStdErrorType, DisplayBoxedStdError);
}

/// Raises `source` and wraps it with `detail`, with a receiver and without one, and checks the
/// whole chain of each.
fn check_both_ways<App, Source, Detail>(
    app: &App,
    source: fn() -> Source,
    detail: Detail,
    expected: &str,
) where
    App: CanRaiseError<Source>
        + CanWrapError<Detail>
        + CanRaiseErrorWithContext<Source>
        + CanWrapErrorWithContext<Detail>,
    App::Error: Display,
    Detail: Clone,
{
    let error = App::wrap_error(App::raise_error(source()), detail.clone());
    assert_eq!(format!("{error:#}"), expected, "without a receiver");

    let error = app.wrap_error_with_context(app.raise_error_with_context(source()), detail);
    assert_eq!(format!("{error:#}"), expected, "with a receiver");
}

fn disk_full() -> io::Error {
    io::Error::other("disk full")
}

fn bad_input() -> String {
    "bad input".to_owned()
}

// Property: for every backend's standard-error, debug, and display provider P, a context that
//   names P under both ways to raise and both ways to wrap gets the same error from
//   `raise_error_with_context` and `wrap_error_with_context` as from `raise_error` and
//   `wrap_error`.
// Relies on: the text that each provider gives without a receiver, which each backend's own tests
//   pin.
// Reaches: the calls with a receiver resolve only through P's own entries for the components with
//   a context, since the context's table names nothing else there.
#[test]
fn test_each_provider_serves_both_ways() {
    check_both_ways(&anyhow::RaiseApp, disk_full, "saving", "saving: disk full");
    check_both_ways(&eyre::RaiseApp, disk_full, "saving", "saving: disk full");
    check_both_ways(
        &std_error::RaiseApp,
        disk_full,
        "saving",
        "saving: disk full",
    );

    let debugged = "\"saving\": \"bad input\"";
    check_both_ways(&anyhow::DebugApp, bad_input, "saving", debugged);
    check_both_ways(&eyre::DebugApp, bad_input, "saving", debugged);
    check_both_ways(&std_error::DebugApp, bad_input, "saving", debugged);

    let displayed = "saving: bad input";
    check_both_ways(&anyhow::DisplayApp, bad_input, "saving", displayed);
    check_both_ways(&eyre::DisplayApp, bad_input, "saving", displayed);
    check_both_ways(&std_error::DisplayApp, bad_input, "saving", displayed);
}
