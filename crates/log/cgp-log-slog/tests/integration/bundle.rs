//! `LogToSlogComponents` wired at `@cgp.core.log` by a context that joins `DefaultNamespace`, with
//! the getter of its logger beside it, with the default common fields and with a context's own.

use cgp::core::field::impls::UseField;
use cgp::prelude::*;
use cgp_log_slog::{LogToSlogComponents, SlogLoggerGetterComponent};

use super::recording::RequestIdFields;
use super::support::{Capture, logger};

/// A context wired to the bundle with its default fields. It holds a `request_id`, which those
/// fields leave out.
#[derive(HasField)]
pub struct DefaultBundleApp {
    pub request_id: u64,
    pub slog_logger: slog::Logger,
}

delegate_components! {
    DefaultBundleApp {
        namespace DefaultNamespace;

        @cgp.core.log: LogToSlogComponents,
        @cgp.log.slog.SlogLoggerGetterComponent: UseField<Symbol!("slog_logger")>,
    }
}

/// A context wired to the bundle with `RequestIdFields`, which reads its `request_id`.
#[derive(HasField)]
pub struct RequestBundleApp {
    pub request_id: u64,
    pub slog_logger: slog::Logger,
}

delegate_components! {
    RequestBundleApp {
        namespace DefaultNamespace;

        @cgp.core.log: LogToSlogComponents<RequestIdFields>,
        @cgp.log.slog.SlogLoggerGetterComponent: UseField<Symbol!("slog_logger")>,
    }
}

#[cgp_fn]
#[handle_log]
fn log_bundled(&self) {
    log_info!(target: "bundle::context", user_id = 42u64; "bundled");
}

// Property: for a context that joins `DefaultNamespace` and wires `@cgp.core.log` to
//   `LogToSlogComponents` with its default fields, a call with a receiver reaches the context's
//   logger with the call's own fields alone.
// Relies on: `LogToSlog`'s recording tests (`recording.rs`); `NoCommonLogFields` gives no key.
// Reaches: the bundle joins the namespace, so the lookup of each logging component's path reaches
//   its own entries, and the getter's path entry gives the logger over the capturing drain.
#[test]
fn default_bundle_records_no_common_field() {
    let capture = Capture::default();
    DefaultBundleApp {
        request_id: 7,
        slog_logger: logger(&capture),
    }
    .log_bundled();

    assert_eq!(
        capture.received("bundle::context")[0].fields,
        ["user_id=u64:42"]
    );
}

// Property: for all providers `F` of the common fields, `LogToSlogComponents<F>` records `F`'s
//   fields ahead of the call's own on every call with a receiver.
// Relies on: `RequestIdFields` gives one value per common key.
// Reaches: the bundle routes `@cgp.core.log.fields` to `RequestIdFields`, which reads the
//   context's `request_id`.
#[test]
fn bundle_with_fields_records_the_context_fields() {
    let capture = Capture::default();
    RequestBundleApp {
        request_id: 7,
        slog_logger: logger(&capture),
    }
    .log_bundled();

    assert_eq!(
        capture.received("bundle::context")[0].fields,
        ["request_id=u64:7", "user_id=u64:42"]
    );
}
