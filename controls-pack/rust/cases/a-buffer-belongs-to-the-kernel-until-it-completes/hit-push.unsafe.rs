/// Only Linux has it.
#[cfg(target_os = "linux")]
pub fn send(ring: &mut io_uring::IoUring, entry: &io_uring::squeue::Entry) {
    // SAFETY: wrong on purpose: nothing says who owns the buffer until the completion.
    drop(unsafe { ring.submission().push(entry) }); //~? clippy::disallowed_methods
}
#[must_use]
pub fn everywhere(ring: held_ffi::inflight::InFlight) -> usize {
    drop(ring);
    ring.pending() //~ E0382
}
