//! `LogToTracingComponents` wired at `@cgp.core.log` alone, by a context that joins
//! `DefaultNamespace`, with the default common fields and with a context's own.

use std::sync::Arc;

use cgp::prelude::*;
use cgp_log_tracing::LogToTracingComponents;
use tracing_core::{Dispatch, Metadata, dispatcher};

use super::recording::RequestIdFields;
use super::support::Recorder;

/// A context wired to the aggregate provider with its default fields. It holds a `request_id`,
/// which those fields leave out.
#[derive(HasField)]
pub struct DefaultFieldsApp {
    pub request_id: u64,
}

delegate_components! {
    DefaultFieldsApp {
        namespace DefaultNamespace;

        @cgp.core.log: LogToTracingComponents,
    }
}

/// A context wired to the aggregate provider with `RequestIdFields`, which reads its `request_id`.
#[derive(HasField)]
pub struct OwnFieldsApp {
    pub request_id: u64,
}

delegate_components! {
    OwnFieldsApp {
        namespace DefaultNamespace;

        @cgp.core.log: LogToTracingComponents<RequestIdFields>,
    }
}

#[cgp_fn]
#[handle_log]
fn log_aggregated(&self) {
    log_info!(target: "aggregate::context", user_id = 42u64; "aggregated");
}

#[cgp_fn]
#[handle_log]
fn log_aggregated_startup() {
    log_warn!(target: "aggregate::static", pid = 7u32; "started");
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
// Reaches: the aggregate provider joins the namespace, so the lookup of each logging component's
// path reaches its own entries; the recorder admits every target.
#[test]
fn default_fields_add_no_common_field() {
    let recorder = record_with(|| {
        DefaultFieldsApp { request_id: 7 }.log_aggregated();
        DefaultFieldsApp::log_aggregated_startup();
    });

    let context = recorder.received("aggregate::context");
    assert_eq!(
        (context[0].names.clone(), context[0].fields.clone()),
        (
            vec!["message", "user_id"],
            vec!["user_id=u64:42".to_owned()]
        ),
    );
    let without_receiver = recorder.received("aggregate::static");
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
// Reaches: the aggregate provider routes `@cgp.core.log.fields` to `RequestIdFields`, which reads
// the context's `request_id`; the recorder admits "aggregate::context".
#[test]
fn fields_parameter_adds_the_context_fields() {
    let recorder = record_with(|| OwnFieldsApp { request_id: 7 }.log_aggregated());

    assert_eq!(
        recorder.received("aggregate::context")[0].fields,
        ["request_id=u64:7", "user_id=u64:42"]
    );
}
