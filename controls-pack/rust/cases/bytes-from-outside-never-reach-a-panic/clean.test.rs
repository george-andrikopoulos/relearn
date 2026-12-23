fn decode(b: &[u8]) -> Result<Vec<u8>, held::bytes::Short> { let mut r = held::bytes::Reader::new(b); let n = usize::from(r.u16()?); r.take(n).map(<[u8]>::to_vec) }
use proptest::prelude::*;
proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::with_cases(1000) })]
    #[test]
    fn no_input_panics(b in proptest::collection::vec(any::<u8>(), 0..40)) { let _ = decode(&b); }
    #[test]
    fn every_prefix_is_an_error(body in proptest::collection::vec(any::<u8>(), 0..40)) {
        let mut m = (body.len() as u16).to_be_bytes().to_vec(); m.extend(&body);
        prop_assert_eq!(decode(&m).unwrap(), body);
        for cut in 0..m.len() { prop_assert!(decode(&m[..cut]).is_err()); }
    }
}
