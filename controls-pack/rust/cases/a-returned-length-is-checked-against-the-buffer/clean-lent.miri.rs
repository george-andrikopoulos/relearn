use held_ffi::lent::lent;
use std::ptr;
#[test]
fn nothing_is_an_empty_slice_and_nonsense_is_none() {
    let words = [1_u32, 2, 3];
    let start = words.as_ptr();
    // SAFETY: null, or a pointer into `words` that is live for the whole test.
    unsafe {
        assert_eq!(lent::<u8>(ptr::null(), 0), Some(&[][..]));
        assert_eq!(lent::<u8>(ptr::null(), 4), None);
        assert_eq!(lent(start, 3), Some(&words[..]));
        assert_eq!(lent(start.cast::<u8>().wrapping_add(1).cast::<u32>(), 1), None);
        assert_eq!(lent(start, usize::MAX), None);
    }
}
