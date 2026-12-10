//! `EnvFilter`'s field-name directive applies to the backend's callsites.

use cgp_log_tracing_tests::{App, Collect, LogDebugWithStatus, LogDebugWithoutStatus};
use tracing_core::{Dispatch, Level, dispatcher};
use tracing_subscriber::EnvFilter;
use tracing_subscriber::layer::SubscriberExt;

// Property: under `EnvFilter`'s `info,[{status}]=debug`, a DEBUG call is recorded when its
//   callsite names a `status` field and dropped when it does not.
// Sample: one DEBUG call whose fields include `status` and one whose fields do not, the two
//   classes the directive separates.
// Relies on: the backend's callsite names every field of the call, which `callsite_in`'s unit
//   tests check.
// Reaches: the directive names a field without a value, so `EnvFilter` decides it from the
//   callsite's field names when the callsite registers.
#[test]
fn field_name_directive_selects_the_calls_naming_the_field() {
    let collect = Collect::default();
    let subscriber = tracing_subscriber::registry()
        .with(EnvFilter::new("info,[{status}]=debug"))
        .with(collect.clone());
    dispatcher::with_default(&Dispatch::new(subscriber), || {
        let app = App::ada();
        app.log_debug_with_status();
        app.log_debug_without_status();
    });

    let events: Vec<_> = collect
        .events()
        .into_iter()
        .map(|event| (event.level, event.message))
        .collect();
    assert_eq!(events, [(Level::DEBUG, "with status".to_owned())]);
}
