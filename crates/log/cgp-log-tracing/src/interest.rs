//! A callsite's cached interest, and the decision it makes before asking the subscriber.

use tracing_core::subscriber::Interest;

const UNSET: u8 = 0xFF;
const NEVER: u8 = 0;
const SOMETIMES: u8 = 1;
const ALWAYS: u8 = 2;

/// A callsite's cached interest, which a [`SiteCallsite`](crate::SiteCallsite) stores as a code in
/// an `AtomicU8`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CachedInterest {
    /// The callsite is not registered yet.
    Unset,
    /// Every subscriber rejects the callsite's events.
    Never,
    /// A subscriber decides each event through `Subscriber::enabled`.
    Sometimes,
    /// Every subscriber accepts the callsite's events.
    Always,
}

impl CachedInterest {
    /// Every cached interest, for a test that checks each.
    pub const ALL: [Self; 4] = [Self::Unset, Self::Never, Self::Sometimes, Self::Always];

    /// The cached interest that a subscriber's `Interest` gives.
    pub fn from_interest(interest: &Interest) -> Self {
        if interest.is_never() {
            Self::Never
        } else if interest.is_always() {
            Self::Always
        } else {
            Self::Sometimes
        }
    }

    /// The code that stores this interest.
    pub fn code(self) -> u8 {
        match self {
            Self::Unset => UNSET,
            Self::Never => NEVER,
            Self::Sometimes => SOMETIMES,
            Self::Always => ALWAYS,
        }
    }

    /// The interest that `code` stores.
    ///
    /// Postcondition: for all `c`, `from_code(c.code()) == c`; a code that no interest stores
    /// reads as `Unset`.
    pub fn from_code(code: u8) -> Self {
        match code {
            NEVER => Self::Never,
            SOMETIMES => Self::Sometimes,
            ALWAYS => Self::Always,
            _ => Self::Unset,
        }
    }
}

/// Whether a call is wanted, given its callsite's cached interest.
///
/// Postcondition: `Never` gives `false` and `Always` gives `true` without calling `enabled`;
/// `Sometimes` and `Unset` give `enabled()`.
pub fn wants_call(interest: CachedInterest, enabled: impl FnOnce() -> bool) -> bool {
    match interest {
        CachedInterest::Never => false,
        CachedInterest::Always => true,
        CachedInterest::Sometimes | CachedInterest::Unset => enabled(),
    }
}
