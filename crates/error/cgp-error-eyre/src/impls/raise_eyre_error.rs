use alloc::string::{String, ToString};
use core::error::Error as StdError;
use core::fmt::Display;

use cgp::core::base::traits::{DisplayImplKind, ErrorImplKind};
use cgp::core::base::types::{IsImplemented, IsUnimplemented};
use cgp::core::error::{
    ErrorRaiser, ErrorRaiserComponent, ErrorRaiserWithContextComponent, ErrorWrapper,
    ErrorWrapperComponent, ErrorWrapperWithContextComponent, RaiseErrorWithoutContext,
    WrapErrorWithoutContext,
};
use cgp::prelude::*;

/// Raises a standard error into [`eyre::Report`] without formatting it, so the source stays
/// available to `downcast_ref` and to the error chain, and wraps a detail with `wrap_err`. The
/// report records the location that called `raise_error`.
///
/// It also raises the formatted message of `#[handle_error]`, a [`FormattedArguments`], as a new
/// error holding its text, and wraps with its text. The raiser picks the conversion through
/// [`ErrorImplKind`] and the wrapper through [`DisplayImplKind`], so one wiring line serves both
/// kinds of source.
///
/// It also serves the components with a context, by handing the call to the context's own raiser
/// and wrapper through [`RaiseErrorWithoutContext`] and [`WrapErrorWithoutContext`].
pub struct RaiseEyreError;

/// Converts a source error of the kind `Kind` into an [`eyre::Report`], for [`RaiseEyreError`].
///
/// A standard error converts with `Into`, keeping its value, and a formatted message becomes a new
/// report holding its text.
pub trait IntoEyreReport<Kind> {
    /// Converts the source error, passing the caller's location on to the report.
    #[track_caller]
    fn into_eyre_report(self) -> eyre::Report;
}

impl<E> IntoEyreReport<IsImplemented> for E
where
    E: StdError + Send + Sync + 'static,
{
    fn into_eyre_report(self) -> eyre::Report {
        self.into()
    }
}

impl IntoEyreReport<IsUnimplemented> for FormattedArguments<'_> {
    fn into_eyre_report(self) -> eyre::Report {
        eyre::Report::msg(self.arguments.to_string())
    }
}

/// Adds a detail of the kind `Kind` to an [`eyre::Report`] with `wrap_err`, for
/// [`RaiseEyreError`].
///
/// A displayable detail wraps the report, and a formatted message wraps it with its text.
pub trait IntoEyreContext<Kind> {
    /// Adds the detail to `report`.
    #[track_caller]
    fn into_eyre_context(self, report: eyre::Report) -> eyre::Report;
}

impl<Detail> IntoEyreContext<IsImplemented> for Detail
where
    Detail: Display + Send + Sync + 'static,
{
    fn into_eyre_context(self, report: eyre::Report) -> eyre::Report {
        report.wrap_err(self)
    }
}

impl IntoEyreContext<IsUnimplemented> for FormattedArguments<'_> {
    fn into_eyre_context(self, report: eyre::Report) -> eyre::Report {
        report.wrap_err::<String>(self.arguments.to_string())
    }
}

#[cgp_impl(RaiseEyreError)]
#[use_type(HasErrorType.{Error = eyre::Report})]
impl<E> ErrorRaiser<E>
where
    E: ErrorImplKind + IntoEyreReport<E::Kind>,
{
    fn raise_error(e: E) -> Error {
        e.into_eyre_report()
    }
}

#[cgp_impl(RaiseEyreError)]
#[use_type(HasErrorType.{Error = eyre::Report})]
impl<Detail> ErrorWrapper<Detail>
where
    Detail: DisplayImplKind + IntoEyreContext<Detail::Kind>,
{
    fn wrap_error(error: Error, detail: Detail) -> Error {
        detail.into_eyre_context(error)
    }
}

delegate_components! {
    RaiseEyreError {
        ErrorRaiserWithContextComponent: RaiseErrorWithoutContext,
        ErrorWrapperWithContextComponent: WrapErrorWithoutContext,
    }
}
