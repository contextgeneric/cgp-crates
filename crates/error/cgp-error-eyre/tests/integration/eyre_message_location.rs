//! A formatted message raised through `RaiseEyreError` records the line that called
//! `raise_error`, as a standard error does: the message's conversion into a report is
//! `#[track_caller]` too, so the location passes through it to eyre. A raise with a context that
//! `RaiseErrorWithoutContext` forwards to the same raiser records its caller's line as well, also
//! when a context names `RaiseEyreError` itself for it.
//!
//! See cgp-knowledge-base/projects/error/cgp-error-eyre/testing.md.

use cgp::core::error::{
    ErrorRaiserComponent, ErrorRaiserWithContextComponent, ErrorTypeProviderComponent,
    ErrorWrapperComponent, RaiseErrorWithoutContext,
};
use cgp::prelude::*;
use cgp_error_eyre::{Error, RaiseEyreError, UseEyreErrorType};

pub struct App;

delegate_components! {
    App {
        ErrorTypeProviderComponent: UseEyreErrorType,
        [ErrorRaiserComponent, ErrorWrapperComponent]: RaiseEyreError,
        ErrorRaiserWithContextComponent: RaiseErrorWithoutContext,
    }
}

/// Names the raiser for both ways to raise, so its own entry forwards the one with a context.
pub struct OneRaiserApp;

delegate_components! {
    OneRaiserApp {
        ErrorTypeProviderComponent: UseEyreErrorType,
        [ErrorRaiserComponent, ErrorRaiserWithContextComponent]: RaiseEyreError,
    }
}

/// The `file:line` the default handler prints under `Location:`, without the column.
fn location(error: &Error) -> String {
    let debug = format!("{error:?}");
    let located = debug
        .split("Location:\n")
        .nth(1)
        .unwrap_or_else(|| panic!("no location in report: {debug}"));
    let location = located.lines().next().unwrap().trim();
    location.rsplit_once(':').unwrap().0.to_owned()
}

fn here(line: u32) -> String {
    format!("{}:{line}", file!())
}

// Property: for a formatted message m, the report that `RaiseEyreError` builds from m records the
//   line of the call that raised it, whether that call is `raise_error` or a
//   `raise_error_with_context` that `RaiseErrorWithoutContext` forwards to `raise_error`, named by
//   the context or by the raiser's own table.
// Relies on: `#[track_caller]` on `CanRaiseError::raise_error`, which `eyre_location.rs` pins for
//   standard errors.
// Concern: the message's conversion is a function between the provider and eyre, so without
//   `#[track_caller]` on `IntoEyreReport::into_eyre_report` the location would be a line in the
//   backend crate.
// Concern: `RaiseErrorWithoutContext` is a further function between the caller and the provider,
//   so without `#[track_caller]` on `raise_error_with_context` the location would be a line in
//   `cgp`.
// Handled: `into_eyre_report` and `raise_error_with_context` are `#[track_caller]` in their trait
//   declarations, which every impl inherits, and `eyre::Report::msg` records `Location::caller()`.
#[test]
fn test_eyre_message_location() {
    let line = line!() + 1;
    let error = App::raise_error(FormattedArguments::new(format_args!("bad input")));
    assert_eq!(location(&error), here(line), "FormattedArguments");

    let line = line!() + 1;
    let error = App.raise_error_with_context(FormattedArguments::new(format_args!("bad input")));
    assert_eq!(location(&error), here(line), "forwarded from the context");

    let line = line!() + 2;
    let message = FormattedArguments::new(format_args!("bad input"));
    let error = OneRaiserApp.raise_error_with_context(message);
    assert_eq!(location(&error), here(line), "forwarded by the raiser");

    // Wrapping with a message keeps the location where the report was first built.
    let error = App::wrap_error(error, FormattedArguments::new(format_args!("while saving")));
    assert_eq!(location(&error), here(line), "wrapped");
}
