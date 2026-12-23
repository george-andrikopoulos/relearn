use proptest::prelude::*;
fn size(m: i64) -> u64 { m.unsigned_abs() }
proptest! {
    // a random i64 is almost never MIN, so the edges are named
    #[test]
    fn a_size_is_the_distance_from_zero(m in prop_oneof![Just(i64::MIN), Just(-1), Just(0), Just(i64::MAX), any::<i64>()]) {
        prop_assert_eq!(i128::from(size(m)), i128::from(m).abs());
    }
}
