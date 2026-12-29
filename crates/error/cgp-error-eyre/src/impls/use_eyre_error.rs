use cgp::core::error::{
    ErrorRaiserComponent, ErrorRaiserWithContextComponent, ErrorTypeProvider,
    ErrorTypeProviderComponent, ErrorWrapperComponent, ErrorWrapperWithContextComponent,
};
use cgp::prelude::*;

use crate::RaiseEyreError;

/// Sets the context's abstract error type to [`eyre::Report`].
pub struct UseEyreErrorType;

#[cgp_impl(UseEyreErrorType)]
impl ErrorTypeProvider {
    type Error = eyre::Report;
}

/// The aggregate provider for every error component under `@cgp.core.error`: [`eyre::Report`] as
/// the error type, and [`RaiseEyreError`] as the raiser and the wrapper, with a context and without
/// one.
///
/// A context in `DefaultNamespace` wires it as `@cgp.core.error: UseEyreError`. Its table is keyed
/// by the bare component keys, so a context can also name it under each key, such as
/// `ErrorTypeProviderComponent: UseEyreError`.
pub struct UseEyreError;

delegate_components! {
    UseEyreError {
        ErrorTypeProviderComponent: UseEyreErrorType,
        [
            ErrorRaiserComponent,
            ErrorWrapperComponent,
            ErrorRaiserWithContextComponent,
            ErrorWrapperWithContextComponent,
        ]: RaiseEyreError,
    }
}
