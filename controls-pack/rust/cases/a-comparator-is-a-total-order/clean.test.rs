use held::{numbers::Score, testing::is_an_order};
use proptest::prelude::*;
fn any_f64() -> impl Strategy<Value = f64> { prop_oneof![any::<f64>(), Just(f64::NAN), Just(0.0), Just(-0.0), -3.0..3.0f64] }
proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::with_cases(2000) })]
    #[test]
    fn the_comparator_is_an_order(a in any_f64(), b in any_f64(), c in any_f64()) {
        if let (Some(a), Some(b), Some(c)) = (Score::new(a), Score::new(b), Score::new(c)) { prop_assert!(is_an_order(Score::cmp, [&a, &b, &c])); }
    }
}
