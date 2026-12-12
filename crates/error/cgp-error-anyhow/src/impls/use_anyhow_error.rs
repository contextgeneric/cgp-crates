use cgp::core::error::{
    ErrorRaiserComponent, ErrorRaiserWithContextComponent, ErrorTypeProvider,
    ErrorTypeProviderComponent, ErrorWrapperComponent, ErrorWrapperWithContextComponent,
    RaiseErrorWithoutContext, WrapErrorWithoutContext,
};
use cgp::prelude::*;

use crate::RaiseAnyhowError;

/// Sets the context's abstract error type to [`anyhow::Error`].
pub struct UseAnyhowErrorType;

#[cgp_impl(UseAnyhowErrorType)]
impl ErrorTypeProvider {
    type Error = anyhow::Error;
}

/// The aggregate provider for every error component under `@cgp.core.error`: [`anyhow::Error`] as
/// the error type, [`RaiseAnyhowError`] as the raiser and the wrapper, and the components with a
/// context forwarded to them through [`RaiseErrorWithoutContext`] and [`WrapErrorWithoutContext`].
///
/// A context in `DefaultNamespace` wires it as `@cgp.core.error: UseAnyhowError`. Its table is
/// keyed by the bare component keys, so a context can also name it under each key, such as
/// `ErrorTypeProviderComponent: UseAnyhowError`.
pub struct UseAnyhowError;

delegate_components! {
    UseAnyhowError {
        ErrorTypeProviderComponent: UseAnyhowErrorType,
        [ErrorRaiserComponent, ErrorWrapperComponent]: RaiseAnyhowError,
        ErrorRaiserWithContextComponent: RaiseErrorWithoutContext,
        ErrorWrapperWithContextComponent: WrapErrorWithoutContext,
    }
}
