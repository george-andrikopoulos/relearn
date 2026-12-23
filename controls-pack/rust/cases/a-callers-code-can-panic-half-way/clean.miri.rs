use held_ffi::testing::panic_everywhere;
fn copy<T: Clone>(from: &[T]) -> Vec<T> {
    let mut to = Vec::with_capacity(from.len());
    let p: *mut T = to.as_mut_ptr();
    for (i, item) in from.iter().enumerate() { let item = item.clone(); unsafe { p.add(i).write(item) }; unsafe { to.set_len(i + 1) }; }
    to
}
#[test]
fn a_clone_may_panic() { panic_everywhere(3, |from| assert_eq!(copy(from).len(), 3)); }
