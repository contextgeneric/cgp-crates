use cgp::core::error::{
    ErrorRaiserComponent, ErrorRaiserWithContextComponent, ErrorTypeProvider,
    ErrorTypeProviderComponent, ErrorWrapperComponent, ErrorWrapperWithContextComponent,
};
use cgp::prelude::*;

use crate::RaiseBoxedStdError;

/// Sets the context's abstract error type to [`Error`](crate::Error), a boxed standard error.
pub struct UseBoxedStdErrorType;

#[cgp_impl(UseBoxedStdErrorType)]
impl ErrorTypeProvider {
    type Error = crate::Error;
}

/// The aggregate provider for every error component under `@cgp.core.error`: a boxed standard
/// [`Error`](crate::Error) as the error type, and [`RaiseBoxedStdError`] as the raiser and the
/// wrapper, with a context and without one.
///
/// A context in `DefaultNamespace` wires it as `@cgp.core.error: UseBoxedStdError`. Its table is
/// keyed by the bare component keys, so a context can also name it under each key, such as
/// `ErrorTypeProviderComponent: UseBoxedStdError`.
pub struct UseBoxedStdError;

delegate_components! {
    UseBoxedStdError {
        ErrorTypeProviderComponent: UseBoxedStdErrorType,
        [
            ErrorRaiserComponent,
            ErrorWrapperComponent,
            ErrorRaiserWithContextComponent,
            ErrorWrapperWithContextComponent,
        ]: RaiseBoxedStdError,
    }
}
