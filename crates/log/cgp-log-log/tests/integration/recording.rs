//! `LogToLog` end to end through `#[handle_log]` functions, under the capturing logger.
//!
//! The logger's maximum level here is TRACE, so the level checks pass every call, and the logger's
//! `enabled` decides alone; `max-level-tests.rs` checks the level checks in a process of its own.

use core::cell::Cell;
use core::fmt;

use cgp::core::log::{
    CommonLogFieldsGetter, CommonLogFieldsGetterComponent, LogFilterComponent, LogOption,
    LogPrimitive, LogValue, LoggerComponent, LoggerWithContextComponent, NoCommonLogFields,
};
use cgp::prelude::*;
use cgp_log_log::LogToLog;
use log::{Level, LevelFilter};

use super::support::{Capture, capture};

#[derive(HasField)]
pub struct LogApp {
    pub name: String,
}

delegate_components! {
    LogApp {
        [LoggerComponent, LoggerWithContextComponent, LogFilterComponent]: LogToLog,
        CommonLogFieldsGetterComponent: NoCommonLogFields,
    }
}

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

#[derive(HasField)]
pub struct RequestApp {
    pub request_id: u64,
}

delegate_components! {
    RequestApp {
        [LoggerComponent, LoggerWithContextComponent, LogFilterComponent]: LogToLog,
        CommonLogFieldsGetterComponent: RequestIdFields,
    }
}

/// A type `cgp-log` does not know, which reaches the backend as `LogPrimitive::Any`.
pub struct RequestId(u64);

impl fmt::Display for RequestId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "req-{}", self.0)
    }
}

impl LogValue for RequestId {
    fn log_value(&self) -> LogPrimitive<'_> {
        LogPrimitive::Any(self)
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
fn log_typed(&self, #[implicit] name: &str) {
    let peer = (10, 20);
    let error = fmt::Error;
    let error: &(dyn std::error::Error + 'static) = &error;
    log_info!(target: "recording::typed", at = line!(),
        unsigned = 3u64, signed = -2i64, wide = u128::MAX, negative = i128::MIN, ratio = 1.5f64,
        flag = true, label = "x", %name, ?peer, error = error, id = RequestId(9),
        owned = String::from("y"), missing = LogOption::<u8>(None);
        "hello {name}"
    );
}

#[cgp_fn]
#[handle_log]
fn log_shared(&self) {
    log_info!(target: "recording::shared", user_id = 42u64; "shared");
}

#[cgp_fn]
#[handle_log]
fn log_startup() {
    log_warn!(target: "recording::static", pid = 7u32; "started");
}

#[cgp_fn]
#[handle_log]
fn log_at_runtime(&self, level: AnyLogLevel) {
    log_any_level!(target: "recording::runtime", level, n = 1u8; "at runtime");
}

#[cgp_fn]
#[handle_log]
fn log_quiet(&self, counter: &Counter) {
    log_info!(target: "recording::quiet", n = counter.bump(); "quiet {}", counter.bump());
}

/// The capturing logger, which rejects the target of `log_quiet`. Every test in the binary takes
/// the logger through it, since the first call fixes the rejected targets.
pub fn logger() -> &'static Capture {
    capture(LevelFilter::Trace, &["recording::quiet"])
}

fn log_app() -> LogApp {
    LogApp {
        name: "Ada".to_owned(),
    }
}

fn request_app() -> RequestApp {
    RequestApp { request_id: 7 }
}

// Property: for all calls the logger admits, the record carries the call's level, target, module
//   path, file, and line, its formatted message, and each field as a key-value under its key;
//   numbers, booleans, strings, and errors reach log's typed visitor methods, a Display or Any
//   value reaches it as its Display text, a Debug value as its Debug text, and an absent value's
//   key is left out.
// Relies on: `LogFields` keeps keys and values aligned by its type; each `LogValue` impl gives its
//   type's variant, by reading.
// Reaches: the logger admits "recording::typed"; the `at` field records `line!()` on the macro
//   call's first line, the line its site names, so the record's line is checked against the source.
//   The `owned` field needs `cgp`'s `alloc` feature, which the crate turns on. CI's build of the
//   crate alone checks the crate's own manifest, since a workspace build takes the feature from any
//   backend.
#[test]
fn recorded_call_carries_its_site_message_and_typed_fields() {
    let logger = logger();
    log_app().log_typed();

    let received = logger.received("recording::typed");
    assert_eq!(received.len(), 1, "the call records once: {received:?}");
    let record = &received[0];
    let line = record.line.expect("the record names its line");
    assert_eq!(
        (
            record.level,
            record.module_path.as_deref(),
            record.file.as_deref(),
            record.message.as_str()
        ),
        (
            Level::Info,
            Some(module_path!()),
            Some(file!()),
            "hello Ada"
        ),
    );
    assert_eq!(
        record.fields,
        [
            format!("at=u64:{line}"),
            "unsigned=u64:3".to_owned(),
            "signed=i64:-2".to_owned(),
            format!("wide=u128:{}", u128::MAX),
            format!("negative=i128:{}", i128::MIN),
            "ratio=f64:1.5".to_owned(),
            "flag=bool:true".to_owned(),
            "label=str:x".to_owned(),
            "name=any:Ada".to_owned(),
            "peer=any:(10, 20)".to_owned(),
            format!("error=error:{}", fmt::Error),
            "id=any:req-9".to_owned(),
            "owned=str:y".to_owned(),
        ],
        "every field but the absent one, in order"
    );
}

// Property: for all contexts, a record logged with a receiver carries the context's common fields
//   ahead of the call's, and none for a context without common fields.
// Relies on: `RequestIdFields` gives one value per common key.
// Reaches: `LogApp` wires `NoCommonLogFields` and `RequestApp` `RequestIdFields`, both calling
//   `log_shared`, whose target the logger admits.
#[test]
fn common_fields_come_ahead_of_the_call_fields() {
    let logger = logger();
    log_app().log_shared();
    request_app().log_shared();

    let fields: Vec<_> = logger
        .received("recording::shared")
        .into_iter()
        .map(|record| record.fields)
        .collect();
    assert_eq!(
        fields,
        [
            vec!["user_id=u64:42".to_owned()],
            vec!["request_id=u64:7".to_owned(), "user_id=u64:42".to_owned()],
        ]
    );
}

// Property: a function without a receiver logs through the backend's `Logger`, whose record
//   carries the call's own fields and none of the context's common fields.
// Reaches: `log_startup` lacks a receiver, so `#[handle_log]` calls `CanLog::log`, and the logger
//   admits "recording::static".
#[test]
fn function_without_a_receiver_logs_without_common_fields() {
    let logger = logger();
    RequestApp::log_startup();

    let received = logger.received("recording::static");
    assert_eq!(received.len(), 1, "the call records once");
    assert_eq!(
        (received[0].level, received[0].fields.clone()),
        (Level::Warn, vec!["pid=u64:7".to_owned()]),
    );
}

// Property: for all five standard levels L, a call at `AnyLogLevel::from(L)` reaches log at the
//   level `AsLogLevel` gives L.
// Relies on: the level tables agree (`unit/levels.rs`).
// Reaches: `RequestApp` wires `AnyLogLevel` through the array key, and the logger admits every
//   level of "recording::runtime" under the TRACE maximum.
#[test]
fn runtime_levels_reach_log_at_their_own_level() {
    let levels = [
        (AnyLogLevel::Trace, Level::Trace),
        (AnyLogLevel::Debug, Level::Debug),
        (AnyLogLevel::Info, Level::Info),
        (AnyLogLevel::Warn, Level::Warn),
        (AnyLogLevel::Error, Level::Error),
    ];
    let logger = logger();
    for (level, _) in levels {
        request_app().log_at_runtime(level);
    }

    let got: Vec<_> = logger
        .received("recording::runtime")
        .into_iter()
        .map(|record| record.level)
        .collect();
    let expected: Vec<_> = levels.iter().map(|(_, level)| *level).collect();
    assert_eq!(got, expected);
}

// Property: for all calls whose filter returns false because the logger's `enabled` rejects their
//   target, neither a field expression nor a format argument runs, and nothing is recorded.
// Relies on: the visitor places the fields and the message inside the filter's `if`.
// Reaches: the levels pass under the TRACE maximum, so the filter asks the logger's `enabled`,
//   which rejects "recording::quiet".
#[test]
fn call_the_logger_rejects_evaluates_no_field_or_argument() {
    let counter = Counter(Cell::new(0));
    let logger = logger();
    log_app().log_quiet(&counter);

    assert_eq!(counter.0.get(), 0, "nothing in the call is evaluated");
    assert!(logger.received("recording::quiet").is_empty());
}
