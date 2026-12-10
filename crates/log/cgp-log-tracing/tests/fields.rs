//! `Fields`, the values of one event after its message.

use cgp::core::log::LogValue;
use cgp_log_tracing::Fields;

fn as_text(value: Option<&dyn LogValue>) -> Option<String> {
    value.map(|value| value.to_string())
}

// Property: Fields::get gives the common values for indices below `common_len` and the call's
// own values after them, whatever `common` holds: each missing common value gives `None`, as
// for a call without a receiver or a provider that gives too few, and an extra one is ignored,
// so the indices always match the callsite's field names.
#[test]
fn get_counts_the_common_keys_whatever_the_common_values_hold() {
    let values: [&dyn LogValue; 2] = [&10u64, &11u64];
    type Case<'a> = (&'a [&'a dyn LogValue], [Option<&'a str>; 4]);
    let cases: [Case<'_>; 4] = [
        (
            &[&1u64, &2u64],
            [Some("1"), Some("2"), Some("10"), Some("11")],
        ),
        (&[&1u64], [Some("1"), None, Some("10"), Some("11")]),
        (&[], [None, None, Some("10"), Some("11")]),
        (
            &[&1u64, &2u64, &3u64],
            [Some("1"), Some("2"), Some("10"), Some("11")],
        ),
    ];
    for (common, expected) in cases {
        let fields = Fields {
            common_len: 2,
            common,
            values: &values,
        };
        assert_eq!(fields.len(), 4, "the common keys and the call's keys");
        let got: Vec<_> = (0..4).map(|i| as_text(fields.get(i))).collect();
        let expected: Vec<_> = expected
            .iter()
            .map(|value| value.map(str::to_owned))
            .collect();
        assert_eq!(got, expected, "{} common values", common.len());
    }
}
