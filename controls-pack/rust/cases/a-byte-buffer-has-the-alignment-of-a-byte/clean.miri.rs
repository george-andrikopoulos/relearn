//! miri: -Zmiri-symbolic-alignment-check
#[test]
fn reads_a_number_at_an_odd_address() {
    let bytes = vec![9_u8, 1, 0, 0, 0, 9, 9, 9];
    let at = bytes[1..5].as_ptr().cast::<std::ffi::c_void>().cast::<u32>();
    assert_eq!(u32::from_le(unsafe { at.read_unaligned() }), 1);
}
