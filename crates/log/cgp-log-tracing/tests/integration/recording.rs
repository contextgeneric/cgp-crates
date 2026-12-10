//! `LogToTracing` end to end through `#[handle_log]` functions, under a recording subscriber.
//!
//! Every subscriber here answers `Interest::sometimes` for every callsite, so a callsite's cached
//! interest never decides, and each test's events reach only its own thread's subscriber through
//! `enabled`; `interest-cache-tests.rs` checks the cached decisions in a process of its own.

use core::cell::Cell;
use core::fmt;

use cgp::core::log::{
    CommonLogFieldsGetter, CommonLogFieldsGetterComponent, LevelInfo, LogEvent, LogFields,
    LogFilterComponent, LogOption, LogPrimitive, LogSite, LogValue, LoggerComponent,
    LoggerWithContextComponent, NoCommonLogFields,
};
use cgp::prelude::*;
use cgp_log_tracing::LogToTracing;
use tracing_core::{Dispatch, Level, Metadata, dispatcher};

use super::support::Recorder;

#[derive(HasField)]
pub struct TracingApp {
    pub name: String,
}

delegate_components! {
    TracingApp {
        [LoggerComponent, LoggerWithContextComponent, LogFilterComponent]: LogToTracing,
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
        [LoggerComponent, LoggerWithContextComponent, LogFilterComponent]: LogToTracing,
        CommonLogFieldsGetterComponent: RequestIdFields,
    }
}

/// A context whose logger repeats `tracing`'s checks, for calls of `log` without the filter.
pub struct RecheckApp;

delegate_components! {
    RecheckApp {
        [LoggerComponent, LoggerWithContextComponent, LogFilterComponent]: LogToTracing<true>,
        CommonLogFieldsGetterComponent: NoCommonLogFields,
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

fn accept_all(_: &Metadata<'_>) -> bool {
    true
}

fn reject_quiet_targets(metadata: &Metadata<'_>) -> bool {
    metadata.target() != "recording::quiet" && metadata.target() != "recording::direct_rejected"
}

/// Runs `f` with a recorder as the thread's subscriber, and returns the recorder.
fn record_with(enabled: fn(&Metadata<'_>) -> bool, f: impl FnOnce()) -> std::sync::Arc<Recorder> {
    let recorder = std::sync::Arc::new(Recorder::sometimes(enabled));
    let dispatch = Dispatch::from(recorder.clone());
    dispatcher::with_default(&dispatch, f);
    recorder
}

fn tracing_app() -> TracingApp {
    TracingApp {
        name: "Ada".to_owned(),
    }
}

fn request_app() -> RequestApp {
    RequestApp { request_id: 7 }
}

// Property: for all calls the subscriber admits, the event carries the call's level, target,
//   file, and line, its formatted message, and each field under its key; numbers, booleans,
//   strings, and errors reach tracing's typed visitor methods, a Display or Any value reaches it
//   as its Display text, a Debug value as its Debug text, and an absent value as no value.
// Relies on: `LogFields` keeps keys and values aligned by its type; each `LogValue` impl gives its
//   type's variant, by reading.
// Reaches: the recorder admits "recording::typed"; the `at` field records `line!()` on the macro
//   call's first line, the line its site names, so the event's line is checked against the source.
//   The `owned` field needs `cgp`'s `alloc` feature, which the crate turns on. CI's build of the
//   crate alone checks the crate's own manifest, since a workspace build takes the feature from any
//   backend.
#[test]
fn recorded_call_carries_its_site_message_and_typed_fields() {
    let recorder = record_with(accept_all, || tracing_app().log_typed());

    let received = recorder.received("recording::typed");
    assert_eq!(received.len(), 1, "the call records once: {received:?}");
    let event = &received[0];
    let line = event.line.expect("the callsite names its line");
    assert_eq!(
        (event.level, event.file.as_deref(), event.message.as_str()),
        (Level::INFO, Some(file!()), "hello Ada"),
    );
    assert_eq!(
        event.fields,
        [
            format!("at=u64:{line}"),
            "unsigned=u64:3".to_owned(),
            "signed=i64:-2".to_owned(),
            format!("wide=u128:{}", u128::MAX),
            format!("negative=i128:{}", i128::MIN),
            "ratio=f64:1.5".to_owned(),
            "flag=bool:true".to_owned(),
            "label=str:x".to_owned(),
            "name=debug:Ada".to_owned(),
            "peer=debug:(10, 20)".to_owned(),
            format!("error=error:{}", fmt::Error),
            "id=debug:req-9".to_owned(),
            "owned=str:y".to_owned(),
        ],
        "every field but the absent one, in order"
    );
    assert!(
        event.names.contains(&"missing"),
        "the callsite still names the absent field: {:?}",
        event.names
    );
}

// Concern: a call with more fields than the largest stack buffer could lose the fields beyond it.
// Handled: `dispatch` moves a call with more than 16 fields to `dispatch_on_heap`, whose buffers
//   hold every field.
// Property: for a call with 40 fields, the event carries all 40, in order.
// Reaches: the recorder admits "recording::wide".
#[test]
fn call_beyond_the_stack_buffers_records_every_field() {
    let recorder = record_with(accept_all, || tracing_app().log_wide());

    let received = recorder.received("recording::wide");
    assert_eq!(received.len(), 1, "the call records once");
    let expected: Vec<String> = (0..40).map(|i| format!("f{i}=u64:{i}")).collect();
    assert_eq!(received[0].fields, expected);
}

// Property: for all contexts calling one generic function, and so one site, an event logged with
//   a receiver carries the context's common fields ahead of the call's, and each set of common
//   keys has its own callsite at the site.
// Relies on: `callsite_in` gives one callsite per site and set of common keys (its unit tests);
//   `RequestIdFields` gives one value per common key.
// Reaches: `TracingApp` wires `NoCommonLogFields` and `RequestApp` `RequestIdFields`, both calling
//   `log_shared`, whose target the recorder admits.
#[test]
fn contexts_sharing_a_site_record_their_own_common_fields() {
    let recorder = record_with(accept_all, || {
        tracing_app().log_shared();
        request_app().log_shared();
        tracing_app().log_shared();
    });

    let received = recorder.received("recording::shared");
    let fields: Vec<_> = received.iter().map(|event| event.fields.clone()).collect();
    assert_eq!(
        fields,
        [
            vec!["user_id=u64:42".to_owned()],
            vec!["request_id=u64:7".to_owned(), "user_id=u64:42".to_owned()],
            vec!["user_id=u64:42".to_owned()],
        ]
    );
    assert_eq!(
        received.iter().map(|event| event.line).collect::<Vec<_>>(),
        [received[0].line; 3],
        "one site"
    );
    assert_ne!(
        received[0].callsite, received[1].callsite,
        "each set of common keys has its own callsite"
    );
    assert_eq!(
        received[0].callsite, received[2].callsite,
        "a context keeps its callsite"
    );
}

// Property: a function without a receiver logs through the backend's `Logger`; its callsite names
//   the context's common fields, and its event leaves them without values.
// Reaches: `log_startup` has no receiver, so `#[handle_log]` calls `CanLog::log`, and the recorder
//   admits "recording::static".
#[test]
fn function_without_a_receiver_logs_without_common_values() {
    let recorder = record_with(accept_all, RequestApp::log_startup);

    let received = recorder.received("recording::static");
    assert_eq!(received.len(), 1, "the call records once");
    assert_eq!(
        (
            received[0].level,
            received[0].names.clone(),
            received[0].fields.clone()
        ),
        (
            Level::WARN,
            vec!["message", "request_id", "pid"],
            vec!["pid=u64:7".to_owned()]
        ),
    );
}

// Property: for all five standard levels L, a call at `AnyLogLevel::from(L)` reaches tracing at
//   the level `AsTracingLevel` gives L, each level through its own callsite at the one site.
// Relies on: the level tables agree (`unit/levels.rs`).
// Reaches: `RequestApp` wires `AnyLogLevel` through the array key, and the recorder admits every
//   level of "recording::runtime".
#[test]
fn runtime_levels_reach_tracing_at_their_own_level() {
    let levels = [
        (AnyLogLevel::Trace, Level::TRACE),
        (AnyLogLevel::Debug, Level::DEBUG),
        (AnyLogLevel::Info, Level::INFO),
        (AnyLogLevel::Warn, Level::WARN),
        (AnyLogLevel::Error, Level::ERROR),
    ];
    let recorder = record_with(accept_all, || {
        for (level, _) in levels {
            request_app().log_at_runtime(level);
        }
    });

    let received = recorder.received("recording::runtime");
    let got: Vec<_> = received.iter().map(|event| event.level).collect();
    let expected: Vec<_> = levels.iter().map(|(_, level)| *level).collect();
    assert_eq!(got, expected);
    for (i, event) in received.iter().enumerate() {
        for other in &received[i + 1..] {
            assert_ne!(event.callsite, other.callsite, "a callsite per level");
        }
    }
}

// Property: for all calls whose filter returns false, neither a field expression nor a format
//   argument runs, and nothing is recorded.
// Relies on: the visitor places the fields and the message inside the filter's `if`.
// Reaches: the recorder's `enabled` rejects "recording::quiet", and its interest is `sometimes`,
//   so the filter asks it.
#[test]
fn rejected_call_evaluates_no_field_or_argument() {
    let counter = Counter(Cell::new(0));
    let recorder = record_with(reject_quiet_targets, || tracing_app().log_quiet(&counter));

    assert_eq!(counter.0.get(), 0, "nothing in the call is evaluated");
    assert!(recorder.received("recording::quiet").is_empty());
}

// Property: with RECHECK, `log` records only what tracing's filters admit, without a call of
//   `log_enabled`.
// Reaches: the test calls `log` directly with an event at a site whose target the recorder's
//   `enabled` rejects, then at one it admits.
#[test]
fn recheck_records_only_what_the_subscriber_admits() {
    static REJECTED: LogSite =
        LogSite::new("recording::direct_rejected", module_path!(), file!(), 1);
    static ADMITTED: LogSite =
        LogSite::new("recording::direct_admitted", module_path!(), file!(), 2);
    let event = |site| LogEvent {
        site,
        message: format_args!("direct"),
        fields: LogFields::new(&["k"], &[&1u64]),
    };
    let recorder = record_with(reject_quiet_targets, || {
        <RecheckApp as CanLog<LevelInfo, LogEvent<'_>>>::log(LevelInfo, event(&REJECTED));
        <RecheckApp as CanLog<LevelInfo, LogEvent<'_>>>::log(LevelInfo, event(&ADMITTED));
    });

    assert!(recorder.received("recording::direct_rejected").is_empty());
    assert_eq!(
        recorder.received("recording::direct_admitted")[0].fields,
        ["k=u64:1"]
    );
}

/// Records one direct call of `n` fields at `site`, `k0 = 0` to `k{n-1} = n - 1`, through
/// `RecheckApp`, and returns the fields the recorder received.
fn record_fields<const N: usize>(site: &'static LogSite) -> Vec<String> {
    let keys: [&'static str; N] =
        core::array::from_fn(|i| &*Box::leak(format!("k{i}").into_boxed_str()));
    let values: [u64; N] = core::array::from_fn(|i| i as u64);
    let refs: [&dyn LogValue; N] = core::array::from_fn(|i| &values[i] as &dyn LogValue);
    let recorder = record_with(accept_all, || {
        <RecheckApp as CanLog<LevelInfo, LogEvent<'_>>>::log(
            LevelInfo,
            LogEvent {
                site,
                message: format_args!("boundary"),
                fields: LogFields::new(&keys, &refs),
            },
        );
    });
    let received = recorder.received(site.target);
    assert_eq!(received.len(), 1, "{N} fields record once");
    received[0].fields.clone()
}

// Concern: `dispatch` picks a stack buffer of 4, 8, or 16 slots by the field count, or the heap
//   beyond 16, so a count at either side of a step could lose or misplace a field.
// Handled: each buffer holds its step's count, `dispatch_with` copies `count` values after the
//   message, and the heap path copies them all.
// Property: for field counts at each side of each step, 0, 4, 5, 8, 9, 16, and 17, the event
//   carries every field, in order.
// Reaches: the direct calls go through `RecheckApp`, whose recheck asks the recorder, which admits
//   every boundary site.
#[test]
fn field_counts_at_each_buffer_step_record_every_field() {
    macro_rules! check {
        ($($n:literal),*) => {$({
            static SITE: LogSite =
                LogSite::new(concat!("recording::boundary_", $n), module_path!(), file!(), $n);
            let expected: Vec<String> = (0..$n).map(|i| format!("k{i}=u64:{i}")).collect();
            assert_eq!(record_fields::<$n>(&SITE), expected, "{} fields", $n);
        })*};
    }
    check!(0, 4, 5, 8, 9, 16, 17);
}
