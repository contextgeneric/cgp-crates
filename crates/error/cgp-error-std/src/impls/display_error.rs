use alloc::boxed::Box;
use alloc::string::ToString;
use core::fmt::Display;

use cgp::core::error::{
    ErrorRaiser, ErrorRaiserComponent, ErrorRaiserWithContextComponent, ErrorWrapper,
    ErrorWrapperComponent, ErrorWrapperWithContextComponent, RaiseErrorWithoutContext,
    WrapErrorWithoutContext,
};
use cgp::prelude::*;

use crate::{StringError, WrapError};

/// Raises any `Display` value as a [`StringError`] formatted with `{}`, and wraps a `Display`
/// detail in a [`WrapError`] the same way. The original value is not kept.
///
/// It also serves the components with a context, by handing the call to the context's own raiser
/// and wrapper through [`RaiseErrorWithoutContext`] and [`WrapErrorWithoutContext`].
pub struct DisplayBoxedStdError;

#[cgp_impl(DisplayBoxedStdError)]
#[use_type(HasErrorType.{Error = crate::Error})]
impl<E> ErrorRaiser<E>
where
    E: Display,
{
    fn raise_error(e: E) -> Error {
        Box::new(StringError::from(e.to_string()))
    }
}

#[cgp_impl(DisplayBoxedStdError)]
#[use_type(HasErrorType.{Error = crate::Error})]
impl<Detail> ErrorWrapper<Detail>
where
    Detail: Display,
{
    fn wrap_error(error: Error, detail: Detail) -> Error {
        Box::new(WrapError {
            detail: detail.to_string(),
            source: error,
        })
    }
}

delegate_components! {
    DisplayBoxedStdError {
        ErrorRaiserWithContextComponent: RaiseErrorWithoutContext,
        ErrorWrapperWithContextComponent: WrapErrorWithoutContext,
    }
}
