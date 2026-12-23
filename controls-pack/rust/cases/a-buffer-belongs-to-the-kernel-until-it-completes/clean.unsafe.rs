use held_ffi::inflight::{Completion, InFlight};
/// The buffer goes in, and comes back with the last completion.
///
/// # Errors
/// When it was not submitted.
pub fn read(ring: &mut InFlight, buffer: Vec<u8>) -> Result<Option<Vec<u8>>, (Vec<u8>, std::io::Error)> {
    let id = ring.submit(buffer, |_id, _address, _len| Ok(()))?;
    // SAFETY: the completion with this id has arrived, and no other follows.
    Ok(unsafe { ring.complete(id, Completion::Last) })
}
