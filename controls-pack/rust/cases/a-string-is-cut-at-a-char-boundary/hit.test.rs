//! fails: char boundary
fn cut(s: &str, max: usize) -> &str { &s[..max.min(s.len())] }
use proptest::prelude::*;
proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::with_cases(2000) })]
    #[test]
    fn a_cut_is_a_prefix_and_never_longer(s in "\\PC{0,20}", max in 0usize..40) {
        let t = cut(&s, max);
        prop_assert!(s.starts_with(t) && t.len() <= max && s.len().min(max) - t.len() < 4);
    }
}
