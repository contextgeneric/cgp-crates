//! `LogToSlogComponents` wired at `@cgp.core.log` by a context that joins `DefaultNamespace`, with
//! the getters of its loggers beside it, with the default common fields and with a context's own.

use cgp::core::field::impls::UseField;
use cgp::prelude::*;
use cgp_log_slog::{
    GlobalSlogLoggerGetterComponent, LogToSlogComponents, SlogLoggerGetterComponent,
};

use super::support::{Capture, GlobalCapture, RequestIdFields, global, logger};

/// A context wired to the aggregate provider with its default fields, and to the global logger for
/// its functions without a receiver. It holds a `request_id`, which those fields leave out.
#[derive(HasField)]
pub struct DefaultFieldsApp {
    pub request_id: u64,
    pub slog_logger: slog::Logger,
}

delegate_components! {
    DefaultFieldsApp {
        namespace DefaultNamespace;

        @cgp.core.log: LogToSlogComponents,
        @cgp.log.slog.SlogLoggerGetterComponent: UseField<Symbol!("slog_logger")>,
        @cgp.log.slog.GlobalSlogLoggerGetterComponent: GlobalCapture,
    }
}

/// A context wired to the aggregate provider with `RequestIdFields`, which reads its `request_id`.
#[derive(HasField)]
pub struct OwnFieldsApp {
    pub request_id: u64,
    pub slog_logger: slog::Logger,
}

delegate_components! {
    OwnFieldsApp {
        namespace DefaultNamespace;

        @cgp.core.log: LogToSlogComponents<RequestIdFields>,
        @cgp.log.slog.SlogLoggerGetterComponent: UseField<Symbol!("slog_logger")>,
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

// Property: for a context that joins `DefaultNamespace` and wires `@cgp.core.log` to
//   `LogToSlogComponents` with its default fields, a call with a receiver reaches the context's
//   logger and one without reaches the global logger, each with the call's own fields alone.
// Relies on: `LogToSlog`'s recording tests (`recording.rs`); `NoCommonLogFields` gives no key.
// Reaches: the aggregate provider joins the namespace, so the lookup of each logging component's
//   path reaches its own entries, and the getters' path entries give the logger over the test's
//   capturing drain and the global one; the global drain's other test logs at another target.
#[test]
fn default_fields_add_no_common_field() {
    let capture = Capture::default();
    DefaultFieldsApp {
        request_id: 7,
        slog_logger: logger(&capture),
    }
    .log_aggregated();
    DefaultFieldsApp::log_aggregated_startup();

    assert_eq!(
        capture.received("aggregate::context")[0].fields,
        ["user_id=u64:42"]
    );
    assert_eq!(
        global().0.received("aggregate::static")[0].fields,
        ["pid=u64:7"]
    );
}

// Property: for all providers `F` of the common fields, `LogToSlogComponents<F>` records `F`'s
//   fields ahead of the call's own on every call with a receiver.
// Relies on: `RequestIdFields` gives one value per common key.
// Reaches: the aggregate provider routes `@cgp.core.log.fields` to `RequestIdFields`, which reads
//   the context's `request_id`.
#[test]
fn fields_parameter_adds_the_context_fields() {
    let capture = Capture::default();
    OwnFieldsApp {
        request_id: 7,
        slog_logger: logger(&capture),
    }
    .log_aggregated();

    assert_eq!(
        capture.received("aggregate::context")[0].fields,
        ["request_id=u64:7", "user_id=u64:42"]
    );
}
