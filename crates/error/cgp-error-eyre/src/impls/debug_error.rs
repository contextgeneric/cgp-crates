use alloc::format;
use core::fmt::Debug;

use cgp::core::error::{
    ErrorRaiser, ErrorRaiserComponent, ErrorRaiserWithContextComponent, ErrorWrapper,
    ErrorWrapperComponent, ErrorWrapperWithContextComponent, RaiseErrorWithoutContext,
    WrapErrorWithoutContext,
};
use cgp::prelude::*;
use eyre::eyre;

/// Raises any `Debug` value into [`eyre::Report`] as a message formatted with `{:?}`, and wraps a
/// `Debug` detail the same way. The original value is not kept.
///
/// It also serves the components with a context, by handing the call to the context's own raiser
/// and wrapper through [`RaiseErrorWithoutContext`] and [`WrapErrorWithoutContext`].
pub struct DebugEyreError;

#[cgp_impl(DebugEyreError)]
#[use_type(HasErrorType.{Error = eyre::Report})]
impl<E> ErrorRaiser<E>
where
    E: Debug,
{
    fn raise_error(e: E) -> Error {
        eyre!("{e:?}")
    }
}

#[cgp_impl(DebugEyreError)]
#[use_type(HasErrorType.{Error = eyre::Report})]
impl<Detail> ErrorWrapper<Detail>
where
    Detail: Debug,
{
    fn wrap_error(error: Error, detail: Detail) -> Error {
        error.wrap_err(format!("{detail:?}"))
    }
}

delegate_components! {
    DebugEyreError {
        ErrorRaiserWithContextComponent: RaiseErrorWithoutContext,
        ErrorWrapperWithContextComponent: WrapErrorWithoutContext,
    }
}
