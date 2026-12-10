//! A new subscriber's filter applies to the backend's callsites that already exist.

use cgp_log_tracing_tests::{App, Collect, LogDebugWithStatus};
use tracing_core::{Dispatch, Level, dispatcher};
use tracing_subscriber::EnvFilter;
use tracing_subscriber::layer::SubscriberExt;

// Property: a callsite registered under a subscriber that drops it records the calls a later
//   subscriber admits, once the first is gone.
// Sample: one DEBUG site, first dropped and then admitted, the one transition the rebuild must
//   carry.
// Relies on: tracing rebuilds every callsite's interest when a dispatcher is created, which the
//   backend's callsites take through `Callsite::set_interest`.
// Reaches: the first subscriber's `debug,e2e::status=info` sets tracing's global level filter to
//   DEBUG, so the DEBUG call passes the backend's level check, registers its callsite, and caches
//   `never` from the target's directive; the second subscriber's `debug` is created after the
//   first is dropped, so the rebuilt interest is its own.
#[test]
fn a_later_subscriber_rebuilds_the_interest_of_existing_callsites() {
    let first = Collect::default();
    let dispatch = Dispatch::new(
        tracing_subscriber::registry()
            .with(EnvFilter::new("debug,e2e::status=info"))
            .with(first.clone()),
    );
    dispatcher::with_default(&dispatch, || App::ada().log_debug_with_status());
    drop(dispatch);

    let second = Collect::default();
    let dispatch = Dispatch::new(
        tracing_subscriber::registry()
            .with(EnvFilter::new("debug"))
            .with(second.clone()),
    );
    dispatcher::with_default(&dispatch, || App::ada().log_debug_with_status());

    assert!(
        first.events().is_empty(),
        "the first subscriber's target directive drops DEBUG"
    );
    let levels: Vec<_> = second
        .events()
        .into_iter()
        .map(|event| event.level)
        .collect();
    assert_eq!(levels, [Level::DEBUG], "the second subscriber admits it");
}
