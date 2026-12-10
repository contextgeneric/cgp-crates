//! `LogToLogComponents` wired in one entry at `@cgp.core.log`, by a context that joins
//! `DefaultNamespace`, with the default common fields and with a context's own.

use cgp::prelude::*;
use cgp_log_log::LogToLogComponents;

use super::support::{RequestIdFields, logger};

/// A context wired to the aggregate provider with its default fields. It holds a `request_id`,
/// which those fields leave out.
#[derive(HasField)]
pub struct DefaultFieldsApp {
    pub request_id: u64,
}

delegate_components! {
    DefaultFieldsApp {
        namespace DefaultNamespace;

        @cgp.core.log: LogToLogComponents,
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

        @cgp.core.log: LogToLogComponents<RequestIdFields>,
    }
}

#[cgp_fn]
#[handle_log]
fn log_aggregated(&self) {
    log_info!(target: "aggregate::default", user_id = 42u64; "aggregated");
}

#[cgp_fn]
#[handle_log]
fn log_aggregated_with_fields(&self) {
    log_info!(target: "aggregate::fields", user_id = 42u64; "aggregated");
}

#[cgp_fn]
#[handle_log]
fn log_aggregated_startup() {
    log_warn!(target: "aggregate::static", pid = 7u32; "started");
}

// Property: for a context that joins `DefaultNamespace` and wires `@cgp.core.log` to
//   `LogToLogComponents` with its default fields, a call with a receiver and one without reach
//   the logger with the call's own fields alone.
// Relies on: `LogToLog`'s recording tests (`recording.rs`); `NoCommonLogFields` gives no key.
// Reaches: the aggregate provider joins the namespace, so the lookup of each logging component's
//   path reaches its own entries; the capturing logger admits the "aggregate::" targets.
#[test]
fn default_fields_add_no_common_field() {
    let logger = logger();
    DefaultFieldsApp { request_id: 7 }.log_aggregated();
    DefaultFieldsApp::log_aggregated_startup();

    assert_eq!(
        logger.received("aggregate::default")[0].fields,
        ["user_id=u64:42"]
    );
    assert_eq!(
        logger.received("aggregate::static")[0].fields,
        ["pid=u64:7"]
    );
}

// Property: for all providers `F` of the common fields, `LogToLogComponents<F>` records `F`'s
//   fields ahead of the call's own on every call with a receiver.
// Relies on: `RequestIdFields` gives one value per common key.
// Reaches: the aggregate provider routes `@cgp.core.log.fields` to `RequestIdFields`, which reads
//   the context's `request_id`; the capturing logger admits "aggregate::fields".
#[test]
fn fields_parameter_adds_the_context_fields() {
    let logger = logger();
    OwnFieldsApp { request_id: 7 }.log_aggregated_with_fields();

    assert_eq!(
        logger.received("aggregate::fields")[0].fields,
        ["request_id=u64:7", "user_id=u64:42"]
    );
}
