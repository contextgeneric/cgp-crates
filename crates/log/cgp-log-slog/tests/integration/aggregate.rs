//! `LogToSlogComponents` wired at `@cgp.core.log` by a context that joins `DefaultNamespace`, with
//! the getter of its logger beside it, with the default common fields and with a context's own.

use cgp::core::field::impls::UseField;
use cgp::prelude::*;
use cgp_log_slog::{LogToSlogComponents, SlogLoggerGetterComponent};

use super::recording::RequestIdFields;
use super::support::{Capture, logger};

/// A context wired to the aggregate provider with its default fields. It holds a `request_id`,
/// which those fields leave out.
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

// Property: for a context that joins `DefaultNamespace` and wires `@cgp.core.log` to
//   `LogToSlogComponents` with its default fields, a call with a receiver reaches the context's
//   logger with the call's own fields alone.
// Relies on: `LogToSlog`'s recording tests (`recording.rs`); `NoCommonLogFields` gives no key.
// Reaches: the aggregate provider joins the namespace, so the lookup of each logging component's
// path reaches its own entries, and the getter's path entry gives the logger over the capturing
// drain.
#[test]
fn default_fields_add_no_common_field() {
    let capture = Capture::default();
    DefaultFieldsApp {
        request_id: 7,
        slog_logger: logger(&capture),
    }
    .log_aggregated();

    assert_eq!(
        capture.received("aggregate::context")[0].fields,
        ["user_id=u64:42"]
    );
}

// Property: for all providers `F` of the common fields, `LogToSlogComponents<F>` records `F`'s
//   fields ahead of the call's own on every call with a receiver.
// Relies on: `RequestIdFields` gives one value per common key.
// Reaches: the aggregate provider routes `@cgp.core.log.fields` to `RequestIdFields`, which reads
// the context's `request_id`.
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
