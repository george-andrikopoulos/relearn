//! fails: Test failed
use held::numbers::NumberError;
fn port(s: &str) -> Result<u16, NumberError> { s.parse::<u16>().map_err(|_| NumberError::NotANumber { text: s.to_owned() }) }
use proptest::prelude::*;
proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::with_cases(1000) })]
    #[test]
    fn a_number_out_of_range_is_named_so(n in any::<i128>()) {
        match port(&n.to_string()) {
            Ok(p) => prop_assert_eq!(i128::from(p), n),
            Err(NumberError::OutOfRange { text, .. }) => prop_assert_eq!(text, n.to_string()),
            Err(other) => prop_assert!(false, "{other}"),
        }
    }
    #[test]
    fn text_is_no_number(s in "[a-z ]{0,5}") { let refused = matches!(port(&s), Err(NumberError::NotANumber { .. })); prop_assert!(refused); }
}
#[test]
fn forty_digits_are_out_of_range() { let r = port(&"9".repeat(40)); assert!(matches!(r, Err(NumberError::OutOfRange { .. })), "Test failed: {r:?}"); }
