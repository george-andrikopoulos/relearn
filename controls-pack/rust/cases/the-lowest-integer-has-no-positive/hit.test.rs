//! fails: MIN has no positive form
use proptest::prelude::*;
fn size(m: i64) -> i64 { m.wrapping_abs() } // what m.abs() gives in a release build
proptest! {
    #[test]
    fn a_size_is_not_negative(m in prop_oneof![Just(i64::MIN), Just(-1), Just(0), Just(i64::MAX), any::<i64>()]) {
        prop_assert!(size(m) >= 0, "MIN has no positive form");
    }
}
