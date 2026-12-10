//! `EnvFilter` filters a call at a level chosen at runtime by that level.

use cgp::prelude::AnyLogLevel;
use cgp_log_tracing_tests::{App, Collect, LogAt};
use tracing_core::{Dispatch, Level, dispatcher};
use tracing_subscriber::EnvFilter;
use tracing_subscriber::layer::SubscriberExt;

// Property: for all five levels chosen at runtime at one site, `EnvFilter`'s
//   `debug,e2e::runtime=info` admits the calls at INFO and above and drops the others.
// Sample: each of the five runtime levels once at one site, which covers the levels the global
//   filter drops, the level the target's directive drops, and the levels it admits.
// Relies on: the backend gives each level its own callsite at a site (its integration tests).
// Reaches: `log_at` logs through `log_any_level!`; the global level filter is DEBUG, so the TRACE
//   call stops at the backend's level check, while the DEBUG call registers its callsite and the
//   target's directive rejects it there.
#[test]
fn env_filter_admits_runtime_levels_by_their_level() {
    let collect = Collect::default();
    let subscriber = tracing_subscriber::registry()
        .with(EnvFilter::new("debug,e2e::runtime=info"))
        .with(collect.clone());
    dispatcher::with_default(&Dispatch::new(subscriber), || {
        let app = App::ada();
        for level in [
            AnyLogLevel::Trace,
            AnyLogLevel::Debug,
            AnyLogLevel::Info,
            AnyLogLevel::Warn,
            AnyLogLevel::Error,
        ] {
            app.log_at(level);
        }
    });

    let levels: Vec<_> = collect
        .events()
        .into_iter()
        .map(|event| event.level)
        .collect();
    assert_eq!(levels, [Level::INFO, Level::WARN, Level::ERROR]);
}
