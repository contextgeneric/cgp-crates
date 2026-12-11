//! The integration tests' shared fixtures: a `tracing` subscriber that records each event it
//! receives, the helpers that install it, and a provider of common fields.

use core::fmt::Debug;
use core::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use cgp::core::log_extra::{CommonLogFieldsGetter, CommonLogFieldsGetterComponent, LogValue};
use cgp::prelude::*;
use tracing_core::field::{Field, Visit};
use tracing_core::span::{Attributes, Id, Record};
use tracing_core::subscriber::Interest;
use tracing_core::{Dispatch, Event, Level, Metadata, Subscriber, dispatcher};

/// An event as the subscriber received it: its metadata's level, target, location, and field
/// names, its message, and each other field as `key=kind:value`, where the kind names the
/// visitor method `tracing` called, so a typed value shows its type.
#[derive(Clone, Debug, PartialEq)]
pub struct Received {
    pub level: Level,
    pub target: String,
    pub file: Option<String>,
    pub line: Option<u32>,
    pub names: Vec<&'static str>,
    pub message: String,
    pub fields: Vec<String>,
    pub callsite: tracing_core::callsite::Identifier,
}

/// Records events, answers `register_callsite` and `enabled` by the functions it holds, and counts
/// both calls for the targets that start with `counted`, when it is set.
pub struct Recorder {
    pub interest: fn(&Metadata<'_>) -> Interest,
    pub enabled: fn(&Metadata<'_>) -> bool,
    pub counted: Option<&'static str>,
    pub registrations: AtomicUsize,
    pub enabled_calls: AtomicUsize,
    pub received: Mutex<Vec<Received>>,
}

impl Recorder {
    /// A recorder that asks `enabled` for every event, so that other tests' subscribers, which
    /// answer the same, cannot change what its thread records.
    pub fn sometimes(enabled: fn(&Metadata<'_>) -> bool) -> Self {
        Self::new(|_| Interest::sometimes(), enabled, None)
    }

    /// A recorder that answers `register_callsite` with `interest` and `enabled` with `enabled`,
    /// counting both calls for the targets that start with `counted`, or none when it is `None`.
    pub fn new(
        interest: fn(&Metadata<'_>) -> Interest,
        enabled: fn(&Metadata<'_>) -> bool,
        counted: Option<&'static str>,
    ) -> Self {
        Self {
            interest,
            enabled,
            counted,
            registrations: AtomicUsize::new(0),
            enabled_calls: AtomicUsize::new(0),
            received: Mutex::default(),
        }
    }

    /// The events received with `target`, in order.
    pub fn received(&self, target: &str) -> Vec<Received> {
        self.received
            .lock()
            .unwrap()
            .iter()
            .filter(|event| event.target == target)
            .cloned()
            .collect()
    }

    fn counts(&self, metadata: &Metadata<'_>) -> bool {
        self.counted
            .is_some_and(|prefix| metadata.target().starts_with(prefix))
    }
}

impl Subscriber for Recorder {
    fn register_callsite(&self, metadata: &'static Metadata<'static>) -> Interest {
        if self.counts(metadata) {
            self.registrations.fetch_add(1, Ordering::SeqCst);
        }
        (self.interest)(metadata)
    }

    fn enabled(&self, metadata: &Metadata<'_>) -> bool {
        if self.counts(metadata) {
            self.enabled_calls.fetch_add(1, Ordering::SeqCst);
        }
        (self.enabled)(metadata)
    }

    fn event(&self, event: &Event<'_>) {
        let metadata = event.metadata();
        let mut visitor = FieldVisitor::default();
        event.record(&mut visitor);
        self.received.lock().unwrap().push(Received {
            level: *metadata.level(),
            target: metadata.target().to_owned(),
            file: metadata.file().map(str::to_owned),
            line: metadata.line(),
            names: metadata.fields().iter().map(|field| field.name()).collect(),
            message: visitor.message,
            fields: visitor.fields,
            callsite: metadata.callsite(),
        });
    }

    fn new_span(&self, _: &Attributes<'_>) -> Id {
        Id::from_u64(1)
    }

    fn record(&self, _: &Id, _: &Record<'_>) {}

    fn record_follows_from(&self, _: &Id, _: &Id) {}

    fn enter(&self, _: &Id) {}

    fn exit(&self, _: &Id) {}
}

#[derive(Default)]
struct FieldVisitor {
    message: String,
    fields: Vec<String>,
}

impl FieldVisitor {
    fn push(&mut self, field: &Field, kind: &str, value: impl Debug) {
        self.fields
            .push(format!("{}={kind}:{value:?}", field.name()));
    }
}

impl Visit for FieldVisitor {
    fn record_i64(&mut self, field: &Field, value: i64) {
        self.push(field, "i64", value);
    }

    fn record_u64(&mut self, field: &Field, value: u64) {
        self.push(field, "u64", value);
    }

    fn record_i128(&mut self, field: &Field, value: i128) {
        self.push(field, "i128", value);
    }

    fn record_u128(&mut self, field: &Field, value: u128) {
        self.push(field, "u128", value);
    }

    fn record_f64(&mut self, field: &Field, value: f64) {
        self.push(field, "f64", value);
    }

    fn record_bool(&mut self, field: &Field, value: bool) {
        self.push(field, "bool", value);
    }

    fn record_str(&mut self, field: &Field, value: &str) {
        self.fields.push(format!("{}=str:{value}", field.name()));
    }

    fn record_error(&mut self, field: &Field, value: &(dyn std::error::Error + 'static)) {
        self.fields.push(format!("{}=error:{value}", field.name()));
    }

    fn record_debug(&mut self, field: &Field, value: &dyn Debug) {
        if field.name() == "message" && self.message.is_empty() {
            self.message = format!("{value:?}");
        } else {
            self.fields
                .push(format!("{}=debug:{value:?}", field.name()));
        }
    }
}

/// The common fields of a context with a `request_id` field: that field alone, under its name.
#[cgp_impl(new RequestIdFields)]
impl CommonLogFieldsGetter {
    const COMMON_LOG_KEYS: &'static [&'static str] = &["request_id"];

    fn with_common_log_values<R>(
        &self,
        #[implicit] request_id: &u64,
        f: impl FnOnce(&[&dyn LogValue]) -> R,
    ) -> R {
        f(&[request_id])
    }
}

/// Admits every event.
pub fn accept_all(_: &Metadata<'_>) -> bool {
    true
}

/// Runs `f` with a recorder as the thread's subscriber, and returns the recorder.
pub fn record_with(enabled: fn(&Metadata<'_>) -> bool, f: impl FnOnce()) -> Arc<Recorder> {
    let recorder = Arc::new(Recorder::sometimes(enabled));
    let dispatch = Dispatch::from(recorder.clone());
    dispatcher::with_default(&dispatch, f);
    recorder
}
