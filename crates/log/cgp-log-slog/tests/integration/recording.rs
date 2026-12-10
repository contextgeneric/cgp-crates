//! `LogToSlog` end to end through `#[handle_log]` functions, under capturing drains.
//!
//! Each context holds its own logger over its own drain, so the tests share only the global logger
//! that a function without a receiver logs to.

use core::cell::Cell;
use core::fmt;
use std::sync::OnceLock;

use cgp::core::field::impls::UseField;
use cgp::core::log::{
    CommonLogFieldsGetter, CommonLogFieldsGetterComponent, LevelDebug, LogEvent,
    LogEventWithContext, LogFields, LogFilterComponent, LogOption, LogPrimitive, LogSite, LogValue,
    LoggerComponent, NoCommonLogFields,
};
use cgp::prelude::*;
use cgp_log_slog::{
    GlobalSlogLoggerGetter, GlobalSlogLoggerGetterComponent, LogToSlog, SlogLoggerGetterComponent,
};
use slog::Level;

use super::support::{Capture, filtered_logger, logger};

#[derive(HasField)]
pub struct SlogApp {
    pub name: String,
    pub slog_logger: slog::Logger,
}

delegate_components! {
    SlogApp {
        [LoggerComponent, LogFilterComponent]: LogToSlog,
        SlogLoggerGetterComponent: UseField<Symbol!("slog_logger")>,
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
    pub slog_logger: slog::Logger,
}

delegate_components! {
    RequestApp {
        [LoggerComponent, LogFilterComponent]: LogToSlog,
        SlogLoggerGetterComponent: UseField<Symbol!("slog_logger")>,
        CommonLogFieldsGetterComponent: RequestIdFields,
    }
}

/// The drain behind the global logger, and that logger.
fn global() -> &'static (Capture, slog::Logger) {
    static GLOBAL: OnceLock<(Capture, slog::Logger)> = OnceLock::new();
    GLOBAL.get_or_init(|| {
        let capture = Capture::default();
        let logger = logger(&capture);
        (capture, logger)
    })
}

#[cgp_impl(new GlobalCapture)]
impl GlobalSlogLoggerGetter {
    fn global_slog_logger() -> &'static slog::Logger {
        &global().1
    }
}

/// A context whose functions without a receiver log to the global logger.
pub struct StaticApp;

delegate_components! {
    StaticApp {
        [LoggerComponent, LogFilterComponent]: LogToSlog,
        GlobalSlogLoggerGetterComponent: GlobalCapture,
    }
}

/// A context whose logger trusts its caller, for calls of `log` without the filter.
#[derive(HasField)]
pub struct TrustApp {
    pub slog_logger: slog::Logger,
}

delegate_components! {
    TrustApp {
        [LoggerComponent, LogFilterComponent]: LogToSlog,
        SlogLoggerGetterComponent: UseField<Symbol!("slog_logger")>,
        CommonLogFieldsGetterComponent: NoCommonLogFields,
    }
}

/// A context whose logger asks the logger's `is_enabled`, for calls of `log` without the filter.
#[derive(HasField)]
pub struct RecheckApp {
    pub slog_logger: slog::Logger,
}

delegate_components! {
    RecheckApp {
        [LoggerComponent, LogFilterComponent]: LogToSlog<true>,
        SlogLoggerGetterComponent: UseField<Symbol!("slog_logger")>,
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
fn log_counted(&self, counter: &Counter) {
    log_info!(target: "recording::dropped", n = counter.bump(); "counted {}", counter.bump());
}

fn slog_app(capture: &Capture, level: Level) -> SlogApp {
    SlogApp {
        name: "Ada".to_owned(),
        slog_logger: filtered_logger(capture, level),
    }
}

// Property: for all calls the logger admits, the record carries the call's level, target as its
//   tag, module path, file, and line, its formatted message, and each field as a key-value under
//   its key; numbers, booleans, strings, and errors reach slog's typed `Serializer` methods, a
//   Display or Any value reaches it as its Display text, a Debug value as its Debug text, and an
//   absent value's key is left out.
// Relies on: `LogFields` keeps keys and values aligned by its type; each `LogValue` impl gives its
//   type's variant, by reading.
// Reaches: the context's logger admits TRACE and above; the `at` field records `line!()` on the
//   macro call's first line, the line its site names, so the record's line is checked against the
//   source.
//   The `owned` field needs `cgp`'s `alloc` feature, which the crate turns on. CI's build of the
//   crate alone checks the crate's own manifest, since a workspace build takes the feature from any
//   backend.
#[test]
fn recorded_call_carries_its_site_message_and_typed_fields() {
    let capture = Capture::default();
    slog_app(&capture, Level::Trace).log_typed();

    let received = capture.received("recording::typed");
    assert_eq!(received.len(), 1, "the call records once: {received:?}");
    let record = &received[0];
    assert_eq!(
        (
            record.level,
            record.module.as_str(),
            record.file.as_str(),
            record.message.as_str()
        ),
        (Level::Info, module_path!(), file!(), "hello Ada"),
    );
    assert_eq!(
        record.fields,
        [
            format!("at=u64:{}", record.line),
            "unsigned=u64:3".to_owned(),
            "signed=i64:-2".to_owned(),
            format!("wide=u128:{}", u128::MAX),
            format!("negative=i128:{}", i128::MIN),
            "ratio=f64:1.5".to_owned(),
            "flag=bool:true".to_owned(),
            "label=str:x".to_owned(),
            "name=fmt:Ada".to_owned(),
            "peer=fmt:(10, 20)".to_owned(),
            format!("error=error:{}", fmt::Error),
            "id=fmt:req-9".to_owned(),
            "owned=str:y".to_owned(),
        ],
        "every field but the absent one, in order"
    );
}

// Property: for all contexts, a record logged with a receiver goes to the context's own logger,
//   carrying the context's common fields ahead of the call's, and none for a context without them.
// Relies on: `RequestIdFields` gives one value per common key.
// Reaches: `SlogApp` wires `NoCommonLogFields` and `RequestApp` `RequestIdFields`, both calling
//   `log_shared` with loggers that admit INFO.
#[test]
fn each_context_logs_its_common_fields_to_its_own_logger() {
    let plain = Capture::default();
    let request = Capture::default();
    slog_app(&plain, Level::Trace).log_shared();
    RequestApp {
        request_id: 7,
        slog_logger: logger(&request),
    }
    .log_shared();

    assert_eq!(
        plain.received("recording::shared")[0].fields,
        ["user_id=u64:42"]
    );
    assert_eq!(
        request.received("recording::shared")[0].fields,
        ["request_id=u64:7", "user_id=u64:42"]
    );
}

// Property: a function without a receiver logs as a `LogEvent` to the logger the context's
//   `HasGlobalSlogLogger` gives, with the call's own fields.
// Reaches: `log_startup` lacks a receiver, so `#[handle_log]` passes a `LogEvent`, and `StaticApp`
//   wires `GlobalCapture`, whose logger records every level.
#[test]
fn function_without_a_receiver_logs_to_the_global_logger() {
    StaticApp::log_startup();

    let received = global().0.received("recording::static");
    assert_eq!(received.len(), 1, "the call records once");
    assert_eq!(
        (received[0].level, received[0].fields.clone()),
        (Level::Warning, vec!["pid=u64:7".to_owned()]),
    );
}

// Property: for all five standard levels L that slog's compile-time maximum admits, a call at
//   `AnyLogLevel::from(L)` reaches slog at the level `AsSlogLevel` gives L, and the filter drops
//   the levels above that maximum.
// Relies on: the level tables agree (`unit/levels.rs`).
// Reaches: `SlogApp` wires `AnyLogLevel` through the array key, and its logger admits TRACE and
//   above, so only the compile-time maximum drops a level: without slog's level features, DEBUG in
//   a debug build and INFO in a release build, by `slog::__slog_static_max_level`'s defaults.
#[test]
fn runtime_levels_reach_slog_at_their_own_level() {
    let levels = [
        (AnyLogLevel::Trace, Level::Trace),
        (AnyLogLevel::Debug, Level::Debug),
        (AnyLogLevel::Info, Level::Info),
        (AnyLogLevel::Warn, Level::Warning),
        (AnyLogLevel::Error, Level::Error),
    ];
    let capture = Capture::default();
    let app = slog_app(&capture, Level::Trace);
    for (level, _) in levels {
        app.log_at_runtime(level);
    }

    let got: Vec<_> = capture
        .received("recording::runtime")
        .into_iter()
        .map(|record| record.level)
        .collect();
    let maximum = if cfg!(debug_assertions) {
        Level::Debug
    } else {
        Level::Info
    };
    let expected: Vec<_> = levels
        .iter()
        .map(|(_, level)| *level)
        .filter(|level| level.is_at_least(maximum))
        .collect();
    assert_eq!(got, expected);
}

// Property: for all calls whose level passes slog's compile-time maximum but not the logger's
//   drains, the filter admits the call, so its field expression and format argument run, and the
//   drain drops the record.
// Reaches: the logger's `LevelFilter` admits WARNING and above, and the call is at INFO, which the
//   compile-time maximum of a debug or a release build without slog's level features admits.
#[test]
fn call_a_drain_drops_still_evaluates_its_fields() {
    let counter = Counter(Cell::new(0));
    let capture = Capture::default();
    slog_app(&capture, Level::Warning).log_counted(&counter);

    assert_eq!(
        counter.0.get(),
        2,
        "the field and the argument run before the drain drops the record"
    );
    assert!(capture.received("recording::dropped").is_empty());
}

// Property: with RECHECK, `log` records nothing at a level the logger's `is_enabled` rejects,
//   without a call of `log_enabled`, while the default `log` trusts its caller and passes the record
//   on.
// Reaches: the test calls `log` directly at DEBUG with each context's logger over a drain whose
//   `is_enabled` rejects DEBUG but which records every record it receives, so only the backend's
//   own check can keep the record from it.
#[test]
fn recheck_drops_records_the_logger_rejects() {
    static SITE: LogSite = LogSite::new("recording::direct", module_path!(), file!(), 1);
    let event = || LogEvent {
        site: &SITE,
        message: format_args!("direct"),
        fields: LogFields::new(&["k"], &[&1u64]),
    };
    let rechecked = Capture::enabled_from(Level::Info);
    let trusted = Capture::enabled_from(Level::Info);
    let recheck_app = RecheckApp {
        slog_logger: logger(&rechecked),
    };
    let trust_app = TrustApp {
        slog_logger: logger(&trusted),
    };
    <RecheckApp as CanLog<LevelDebug, LogEventWithContext<'_, RecheckApp>>>::log(
        LevelDebug,
        LogEventWithContext {
            context: &recheck_app,
            event: event(),
        },
    );
    <TrustApp as CanLog<LevelDebug, LogEventWithContext<'_, TrustApp>>>::log(
        LevelDebug,
        LogEventWithContext {
            context: &trust_app,
            event: event(),
        },
    );

    assert!(
        rechecked.received("recording::direct").is_empty(),
        "the recheck drops the record"
    );
    assert_eq!(
        trusted.received("recording::direct")[0].fields,
        ["k=u64:1"],
        "the default logger passes it to the drain"
    );
}
