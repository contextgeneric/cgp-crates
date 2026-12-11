//! `LogToTracing`'s fast path under `tracing`'s real registry: each callsite registers once, and
//! a cached `always` or `never` decides without the subscriber's `enabled`.
//!
//! A callsite's cached interest combines every live dispatcher's answer, so this binary holds a
//! single test, and no other test's subscriber shares its process.

#[path = "integration/support.rs"]
pub mod support;

use core::cell::Cell;
use core::sync::atomic::Ordering;
use std::sync::Arc;

use cgp::core::log::{LoggerComponent, LoggerWithContextComponent};
use cgp::core::log_extra::{CommonLogFieldsGetterComponent, LogFilterComponent, NoCommonLogFields};
use cgp::prelude::*;
use cgp_log_tracing::LogToTracing;
use support::Recorder;
use tracing_core::subscriber::Interest;
use tracing_core::{Dispatch, Metadata, dispatcher};

pub struct App;

delegate_components! {
    App {
        [LoggerComponent, LoggerWithContextComponent, LogFilterComponent]: LogToTracing,
        CommonLogFieldsGetterComponent: NoCommonLogFields,
    }
}

/// Counts the evaluations of the expressions a call passes.
pub struct Counter(Cell<u32>);

impl Counter {
    fn bump(&self) -> u32 {
        self.0.set(self.0.get() + 1);
        self.0.get()
    }
}

#[cgp_fn]
#[handle_log]
fn log_wanted(&self) {
    log_info!(target: "cache::always", n = 1u64; "wanted");
}

#[cgp_fn]
#[handle_log]
fn log_unwanted(&self, counter: &Counter) {
    log_info!(target: "cache::never", n = counter.bump(); "unwanted {}", counter.bump());
}

fn interest_by_target(metadata: &Metadata<'_>) -> Interest {
    if metadata.target() == "cache::always" {
        Interest::always()
    } else {
        Interest::never()
    }
}

fn enabled_by_target(metadata: &Metadata<'_>) -> bool {
    metadata.target() == "cache::always"
}

// Property: for each site and level, the backend registers one callsite once, and a cached
//   `always` or `never` decides each call without the subscriber's `enabled`: the always site
//   records every call, and the never site records none and evaluates nothing.
// Relies on: `callsite_in` registers each callsite once (its unit tests); `wants_call` asks
//   `enabled` only for `sometimes` and `Unset` (its unit test).
// Reaches: the recorder is the process's only dispatcher, so its `register_callsite` answer is the
//   callsite's cached interest; each site is called twice, so the second call runs on the cache.
#[test]
fn cached_interest_decides_without_enabled_and_each_callsite_registers_once() {
    let recorder = Arc::new(Recorder::new(
        interest_by_target,
        enabled_by_target,
        Some("cache::"),
    ));
    let counter = Counter(Cell::new(0));
    dispatcher::with_default(&Dispatch::from(recorder.clone()), || {
        for _ in 0..2 {
            App.log_wanted();
            App.log_unwanted(&counter);
        }
    });

    assert_eq!(
        recorder.received("cache::always").len(),
        2,
        "the always site records each call"
    );
    assert!(
        recorder.received("cache::never").is_empty(),
        "the never site records nothing"
    );
    assert_eq!(counter.0.get(), 0, "the never site evaluates nothing");
    assert_eq!(
        recorder.enabled_calls.load(Ordering::SeqCst),
        0,
        "the cached interest decides every call"
    );
    assert_eq!(
        recorder.registrations.load(Ordering::SeqCst),
        2,
        "each site's callsite registers once"
    );
}
