use alloc::boxed::Box;
use alloc::format;
use core::fmt::Debug;

use cgp::core::error::{
    ErrorRaiser, ErrorRaiserComponent, ErrorRaiserWithContextComponent, ErrorWrapper,
    ErrorWrapperComponent, ErrorWrapperWithContextComponent, RaiseErrorWithoutContext,
    WrapErrorWithoutContext,
};
use cgp::prelude::*;

use crate::{StringError, WrapError};

/// Raises any `Debug` value as a [`StringError`] formatted with `{:?}`, and wraps a `Debug` detail
/// in a [`WrapError`] the same way. The original value is not kept.
///
/// It also serves the components with a context, by handing the call to the context's own raiser
/// and wrapper through [`RaiseErrorWithoutContext`] and [`WrapErrorWithoutContext`].
pub struct DebugBoxedStdError;

#[cgp_impl(DebugBoxedStdError)]
#[use_type(HasErrorType.{Error = crate::Error})]
impl<E> ErrorRaiser<E>
where
    E: Debug,
{
    fn raise_error(e: E) -> Error {
        Box::new(StringError::from(format!("{e:?}")))
    }
}

#[cgp_impl(DebugBoxedStdError)]
#[use_type(HasErrorType.{Error = crate::Error})]
impl<Detail> ErrorWrapper<Detail>
where
    Detail: Debug,
{
    fn wrap_error(error: Error, detail: Detail) -> Error {
        Box::new(WrapError {
            detail: format!("{detail:?}"),
            source: error,
        })
    }
}

delegate_components! {
    DebugBoxedStdError {
        ErrorRaiserWithContextComponent: RaiseErrorWithoutContext,
        ErrorWrapperWithContextComponent: WrapErrorWithoutContext,
    }
}
