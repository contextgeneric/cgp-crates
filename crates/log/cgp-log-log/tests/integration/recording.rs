//! `LogToLog` end to end through `#[handle_log]` functions, under the capturing logger.
//!
//! The logger's maximum level here is TRACE, so the level checks pass every call, and the logger's
//! `enabled` decides alone; `max-level-tests.rs` checks the level checks in a process of its own.

use core::cell::Cell;
use core::fmt;

use cgp::core::log::{
    CommonLogFieldsGetter, CommonLogFieldsGetterComponent, LogFilterComponent, LogOption,
    LogPrimitive, LogValue, LoggerComponent, NoCommonLogFields,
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
        [LoggerComponent, LogFilterComponent]: LogToLog,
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
        [LoggerComponent, LogFilterComponent]: LogToLog,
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
        missing = LogOption::<u8>(None);
        "hello {name}"
    );
}

#[cgp_fn]
#[handle_log]
fn log_wide(&self) {
    log_info!(target: "recording::wide",
        f0 = 0u64, f1 = 1u64, f2 = 2u64, f3 = 3u64, f4 = 4u64, f5 = 5u64,
        f6 = 6u64, f7 = 7u64, f8 = 8u64, f9 = 9u64, f10 = 10u64, f11 = 11u64,
        f12 = 12u64, f13 = 13u64, f14 = 14u64, f15 = 15u64, f16 = 16u64, f17 = 17u64,
        f18 = 18u64, f19 = 19u64, f20 = 20u64, f21 = 21u64, f22 = 22u64, f23 = 23u64,
        f24 = 24u64, f25 = 25u64, f26 = 26u64, f27 = 27u64, f28 = 28u64, f29 = 29u64,
        f30 = 30u64, f31 = 31u64, f32 = 32u64, f33 = 33u64, f34 = 34u64, f35 = 35u64,
        f36 = 36u64, f37 = 37u64, f38 = 38u64, f39 = 39u64;
        "wide"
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

/// The capturing logger, which rejects the target of `log_quiet`.
fn logger() -> &'static Capture {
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
        ],
        "every field but the absent one, in order"
    );
}

// Property: for a call with 40 fields, the record carries all 40, in order.
// Reaches: the logger admits "recording::wide".
#[test]
fn wide_call_records_every_field() {
    let logger = logger();
    log_app().log_wide();

    let received = logger.received("recording::wide");
    assert_eq!(received.len(), 1, "the call records once");
    let expected: Vec<String> = (0..40).map(|i| format!("f{i}=u64:{i}")).collect();
    assert_eq!(received[0].fields, expected);
}

// Property: for all contexts calling one generic function, and so one site, a record logged with
//   a receiver carries the context's common fields ahead of the call's.
// Relies on: `RequestIdFields` gives one value per common key.
// Reaches: `LogApp` wires `NoCommonLogFields` and `RequestApp` `RequestIdFields`, both calling
//   `log_shared`, whose target the logger admits.
#[test]
fn contexts_sharing_a_site_record_their_own_common_fields() {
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

// Property: a function without a receiver logs through the backend as a `LogEvent`, whose record
//   carries the call's own fields and none of the context's common fields.
// Reaches: `log_startup` has no receiver, so `#[handle_log]` passes a `LogEvent`, and the logger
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
