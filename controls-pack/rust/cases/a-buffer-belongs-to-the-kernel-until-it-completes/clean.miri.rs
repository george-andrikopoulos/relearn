use held_ffi::inflight::{Completion, InFlight};
fn submit(ring: &mut InFlight) -> (u64, *mut u8) {
    let mut kernel = std::ptr::null_mut();
    let id = ring.submit(vec![0; 8], |_, address, _| { kernel = address; Ok(()) }).unwrap();
    (id, kernel)
}
#[test]
fn a_dropped_ring_keeps_the_buffer() {
    let mut ring = InFlight::new();
    let (_, kernel) = submit(&mut ring);
    drop(ring);
    unsafe { kernel.write(1) };
}
#[test]
fn it_comes_back_after_the_last_completion_only() {
    let mut ring = InFlight::new();
    let (id, kernel) = submit(&mut ring);
    assert!(unsafe { ring.complete(id, Completion::MoreFollows) }.is_none());
    unsafe { kernel.write(1) };
    assert_eq!(unsafe { ring.complete(id, Completion::Last) }.unwrap()[0], 1);
    assert_eq!(ring.pending(), 0);
}
#[test]
fn a_failed_submit_gives_it_back() {
    let mut ring = InFlight::new();
    let refused = ring.submit(vec![7], |_, _, _| Err(std::io::Error::other("full")));
    assert_eq!(refused.unwrap_err().0, [7]);
}
