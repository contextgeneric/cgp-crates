//! `LogToLog`'s level checks under `log`'s global maximum level of INFO.
//!
//! `log`'s maximum level is global to the process, so these tests run in a binary of their own,
//! whose capturing logger sets it to INFO and admits every target.

#[path = "integration/support.rs"]
pub mod support;

use core::cell::Cell;

use cgp::core::log::{LevelDebug, LoggerComponent, LoggerWithContextComponent};
use cgp::core::log_extra::{
    CommonLogFieldsGetterComponent, LogEvent, LogFields, LogFilterComponent, LogSite,
    NoCommonLogFields,
};
use cgp::prelude::*;
use cgp_log_log::LogToLog;
use log::LevelFilter;
use support::{Capture, capture};

pub struct App;

delegate_components! {
    App {
        [LoggerComponent, LoggerWithContextComponent, LogFilterComponent]: LogToLog,
        CommonLogFieldsGetterComponent: NoCommonLogFields,
    }
}

/// A context whose logger repeats `log`'s level checks, for calls of `log` without the filter.
pub struct RecheckApp;

delegate_components! {
    RecheckApp {
        [LoggerComponent, LoggerWithContextComponent, LogFilterComponent]: LogToLog<true>,
        CommonLogFieldsGetterComponent: NoCommonLogFields,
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
fn log_debug(&self, counter: &Counter) {
    log_debug!(target: "max_level::filtered", n = counter.bump(); "debug {}", counter.bump());
}

fn logger() -> &'static Capture {
    capture(LevelFilter::Info, &[])
}

// Property: for all calls at a level above `log`'s global maximum, the filter returns false, so
//   neither a field expression nor a format argument runs, and nothing is recorded.
// Reaches: the maximum is INFO and the call is at DEBUG, while the logger admits every target, so
//   only the filter's level check can stop the call.
#[test]
fn call_above_the_maximum_level_evaluates_nothing() {
    let counter = Counter(Cell::new(0));
    let logger = logger();
    App.log_debug(&counter);

    assert_eq!(counter.0.get(), 0, "nothing in the call is evaluated");
    assert!(logger.received("max_level::filtered").is_empty());
}

// Property: with RECHECK, `log` records nothing above `log`'s global maximum level without a call
//   of `log_enabled`, while the default `log` trusts its caller and passes the record on.
// Reaches: the test calls `log` directly at DEBUG under the INFO maximum, at sites whose targets
//   the logger admits, so only the backend's own level check can drop the record.
#[test]
fn recheck_drops_records_above_the_maximum_level() {
    static RECHECKED: LogSite = LogSite::new("max_level::rechecked", module_path!(), file!(), 1);
    static TRUSTED: LogSite = LogSite::new("max_level::trusted", module_path!(), file!(), 2);
    let event = |site| LogEvent {
        site,
        message: format_args!("direct"),
        fields: LogFields::new(&["k"], &[&1u64]),
    };
    let logger = logger();
    <RecheckApp as CanLog<LevelDebug, LogEvent<'_>>>::log(LevelDebug, event(&RECHECKED));
    <App as CanLog<LevelDebug, LogEvent<'_>>>::log(LevelDebug, event(&TRUSTED));

    assert!(
        logger.received("max_level::rechecked").is_empty(),
        "the recheck drops the record"
    );
    assert_eq!(
        logger.received("max_level::trusted")[0].fields,
        ["k=u64:1"],
        "the default logger passes it to the logger"
    );
}
