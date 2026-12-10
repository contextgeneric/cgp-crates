//! `LogToTracingComponents` wired at `@cgp.core.log` alone, by a context that joins
//! `DefaultNamespace`, with the default common fields and with a context's own.

use std::sync::Arc;

use cgp::prelude::*;
use cgp_log_tracing::LogToTracingComponents;
use tracing_core::{Dispatch, Metadata, dispatcher};

use super::recording::RequestIdFields;
use super::support::Recorder;

/// A context wired to the bundle with its default fields. It holds a `request_id`, which those
/// fields leave out.
#[derive(HasField)]
pub struct DefaultBundleApp {
    pub request_id: u64,
}

delegate_components! {
    DefaultBundleApp {
        namespace DefaultNamespace;

        @cgp.core.log: LogToTracingComponents,
    }
}

/// A context wired to the bundle with `RequestIdFields`, which reads its `request_id`.
#[derive(HasField)]
pub struct RequestBundleApp {
    pub request_id: u64,
}

delegate_components! {
    RequestBundleApp {
        namespace DefaultNamespace;

        @cgp.core.log: LogToTracingComponents<RequestIdFields>,
    }
}

#[cgp_fn]
#[handle_log]
fn log_bundled(&self) {
    log_info!(target: "bundle::context", user_id = 42u64; "bundled");
}

#[cgp_fn]
#[handle_log]
fn log_bundled_startup() {
    log_warn!(target: "bundle::static", pid = 7u32; "started");
}

fn accept_all(_: &Metadata<'_>) -> bool {
    true
}

/// Runs `f` with a recorder as the thread's subscriber, and returns the recorder.
fn record_with(f: impl FnOnce()) -> Arc<Recorder> {
    let recorder = Arc::new(Recorder::sometimes(accept_all));
    let dispatch = Dispatch::from(recorder.clone());
    dispatcher::with_default(&dispatch, f);
    recorder
}

// Property: for a context that joins `DefaultNamespace` and wires `@cgp.core.log` to
//   `LogToTracingComponents` with its default fields, a call with a receiver and one without reach
//   tracing with the call's own fields alone, and their callsites name no common field.
// Relies on: `LogToTracing`'s recording tests (`recording.rs`); `NoCommonLogFields` gives no key.
// Reaches: the bundle joins the namespace, so the lookup of each logging component's path reaches
//   its own entries; the recorder admits every target.
#[test]
fn default_bundle_records_no_common_field() {
    let recorder = record_with(|| {
        DefaultBundleApp { request_id: 7 }.log_bundled();
        DefaultBundleApp::log_bundled_startup();
    });

    let context = recorder.received("bundle::context");
    assert_eq!(
        (context[0].names.clone(), context[0].fields.clone()),
        (
            vec!["message", "user_id"],
            vec!["user_id=u64:42".to_owned()]
        ),
    );
    let without_receiver = recorder.received("bundle::static");
    assert_eq!(
        (
            without_receiver[0].names.clone(),
            without_receiver[0].fields.clone()
        ),
        (vec!["message", "pid"], vec!["pid=u64:7".to_owned()]),
    );
}

// Property: for all providers `F` of the common fields, `LogToTracingComponents<F>` records `F`'s
//   fields ahead of the call's own on every call with a receiver.
// Relies on: `RequestIdFields` gives one value per common key.
// Reaches: the bundle routes `@cgp.core.log.fields` to `RequestIdFields`, which reads the
//   context's `request_id`; the recorder admits "bundle::context".
#[test]
fn bundle_with_fields_records_the_context_fields() {
    let recorder = record_with(|| RequestBundleApp { request_id: 7 }.log_bundled());

    assert_eq!(
        recorder.received("bundle::context")[0].fields,
        ["request_id=u64:7", "user_id=u64:42"]
    );
}
