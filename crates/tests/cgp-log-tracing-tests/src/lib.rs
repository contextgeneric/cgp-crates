//! End-to-end tests of `cgp-log-tracing` under `tracing-subscriber`'s `EnvFilter` and `fmt`.
//!
//! The library holds the context and the `#[handle_log]` functions the tests call, and a layer
//! that collects the events a filter admits. A callsite's cached interest combines every live
//! dispatcher's answer, so each test binary under `tests/` holds a single test.

use std::sync::{Arc, Mutex};

use cgp::core::log_extra::NoCommonLogFields;
use cgp::prelude::*;
use cgp_log_tracing::LogToTracing;
use tracing_core::{Event, Level, Subscriber};
use tracing_subscriber::layer::{Context, Layer};

/// A context that joins `DefaultNamespace` and wires `LogToTracing` for both loggers and the filter
/// by their paths, without common fields.
#[derive(HasField)]
pub struct App {
    /// The name the greeting logs.
    pub name: String,
}

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.core.log.[logger, filter]: LogToTracing,
        @cgp.core.log.fields: NoCommonLogFields,
    }
}

impl App {
    /// An `App` named Ada.
    pub fn ada() -> Self {
        Self {
            name: "Ada".to_owned(),
        }
    }
}

/// Logs a greeting at INFO, with a `user_id` field.
#[cgp_fn]
#[handle_log]
pub fn greet(&self, #[implicit] name: &str) {
    log_info!(user_id = 42u64; "Hello, {name}!");
}

/// Logs at DEBUG with a `status` field.
#[cgp_fn]
#[handle_log]
pub fn log_debug_with_status(&self) {
    log_debug!(target: "e2e::status", status = 404u16; "with status");
}

/// Logs at DEBUG without a `status` field.
#[cgp_fn]
#[handle_log]
pub fn log_debug_without_status(&self) {
    log_debug!(target: "e2e::status", detail = 1u8; "without status");
}

/// Logs at a level chosen at runtime.
#[cgp_fn]
#[handle_log]
pub fn log_at(&self, level: AnyLogLevel) {
    log_any_level!(target: "e2e::runtime", level, n = 1u8; "at runtime");
}

/// An event a filter admitted: its level, target, and message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Collected {
    /// The event's level.
    pub level: Level,
    /// The event's target.
    pub target: String,
    /// The event's formatted message.
    pub message: String,
}

/// A layer that collects each event the layers before it admit.
#[derive(Clone, Default)]
pub struct Collect(pub Arc<Mutex<Vec<Collected>>>);

impl Collect {
    /// The events collected so far.
    pub fn events(&self) -> Vec<Collected> {
        self.0.lock().unwrap().clone()
    }
}

impl<S: Subscriber> Layer<S> for Collect {
    fn on_event(&self, event: &Event<'_>, _: Context<'_, S>) {
        struct Message(String);
        impl tracing_core::field::Visit for Message {
            fn record_debug(&mut self, field: &tracing_core::Field, value: &dyn core::fmt::Debug) {
                if field.name() == "message" {
                    self.0 = format!("{value:?}");
                }
            }
        }
        let mut message = Message(String::new());
        event.record(&mut message);
        self.0.lock().unwrap().push(Collected {
            level: *event.metadata().level(),
            target: event.metadata().target().to_owned(),
            message: message.0,
        });
    }
}
