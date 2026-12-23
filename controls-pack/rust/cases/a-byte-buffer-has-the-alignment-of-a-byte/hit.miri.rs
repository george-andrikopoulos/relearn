//! fails: Undefined Behavior
//! miri: -Zmiri-symbolic-alignment-check
// The flag takes the luck away: an address that happens to be a multiple of 4 is reported too.
#[test]
fn reads_a_number() {
    let bytes = vec![1_u8, 0, 0, 0, 9, 9, 9, 9];
    assert_eq!(unsafe { bytes.as_ptr().cast::<std::ffi::c_void>().cast::<u32>().read() }, 1);
}
