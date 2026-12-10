//! The cached interest's codes and the decision it makes before asking the subscriber.

use core::cell::Cell;

use cgp_log_tracing::{CachedInterest, wants_call};

// Property: the postcondition of wants_call, checked over every cached interest, with `enabled`
// answering true and false: Never and Always decide without asking, Sometimes and Unset ask.
#[test]
fn wants_call_asks_enabled_only_when_the_cache_cannot_decide() {
    for interest in CachedInterest::ALL {
        let decided = match interest {
            CachedInterest::Never => Some(false),
            CachedInterest::Always => Some(true),
            CachedInterest::Sometimes | CachedInterest::Unset => None,
        };
        for answer in [false, true] {
            let asked = Cell::new(false);
            let wanted = wants_call(interest, || {
                asked.set(true);
                answer
            });
            assert_eq!(
                wanted,
                decided.unwrap_or(answer),
                "{interest:?}, enabled {answer}"
            );
            assert_eq!(asked.get(), decided.is_none(), "{interest:?} asks enabled");
        }
    }
}

// Property: the postcondition of CachedInterest::from_code: for all cached interests c,
// from_code(c.code()) == c.
#[test]
fn cached_interest_codes_round_trip() {
    for interest in CachedInterest::ALL {
        assert_eq!(CachedInterest::from_code(interest.code()), interest);
    }
}
