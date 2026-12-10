//! `LogToLogComponents` wired at `@cgp.core.log` alone, by a context that joins `DefaultNamespace`,
//! with the default common fields and with a context's own.

use cgp::prelude::*;
use cgp_log_log::LogToLogComponents;

use super::recording::{RequestIdFields, logger};

/// A context wired to the bundle with its default fields. It holds a `request_id`, which those
/// fields leave out.
#[derive(HasField)]
pub struct DefaultBundleApp {
    pub request_id: u64,
}

delegate_components! {
    DefaultBundleApp {
        namespace DefaultNamespace;

        @cgp.core.log: LogToLogComponents,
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

        @cgp.core.log: LogToLogComponents<RequestIdFields>,
    }
}

#[cgp_fn]
#[handle_log]
fn log_bundled(&self) {
    log_info!(target: "bundle::default", user_id = 42u64; "bundled");
}

#[cgp_fn]
#[handle_log]
fn log_bundled_with_fields(&self) {
    log_info!(target: "bundle::fields", user_id = 42u64; "bundled");
}

#[cgp_fn]
#[handle_log]
fn log_bundled_startup() {
    log_warn!(target: "bundle::static", pid = 7u32; "started");
}

// Property: for a context that joins `DefaultNamespace` and wires `@cgp.core.log` to
//   `LogToLogComponents` with its default fields, a call with a receiver and one without reach
//   the logger with the call's own fields alone.
// Relies on: `LogToLog`'s recording tests (`recording.rs`); `NoCommonLogFields` gives no key.
// Reaches: the bundle joins the namespace, so the lookup of each logging component's path reaches
//   its own entries; the capturing logger admits the "bundle::" targets.
#[test]
fn default_bundle_records_no_common_field() {
    let logger = logger();
    DefaultBundleApp { request_id: 7 }.log_bundled();
    DefaultBundleApp::log_bundled_startup();

    assert_eq!(
        logger.received("bundle::default")[0].fields,
        ["user_id=u64:42"]
    );
    assert_eq!(logger.received("bundle::static")[0].fields, ["pid=u64:7"]);
}

// Property: for all providers `F` of the common fields, `LogToLogComponents<F>` records `F`'s
//   fields ahead of the call's own on every call with a receiver.
// Relies on: `RequestIdFields` gives one value per common key.
// Reaches: the bundle routes `@cgp.core.log.fields` to `RequestIdFields`, which reads the
//   context's `request_id`; the capturing logger admits "bundle::fields".
#[test]
fn bundle_with_fields_records_the_context_fields() {
    let logger = logger();
    RequestBundleApp { request_id: 7 }.log_bundled_with_fields();

    assert_eq!(
        logger.received("bundle::fields")[0].fields,
        ["request_id=u64:7", "user_id=u64:42"]
    );
}
