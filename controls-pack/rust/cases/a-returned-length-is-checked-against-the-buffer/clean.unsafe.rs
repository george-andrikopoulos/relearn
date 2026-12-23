use held_ffi::call::{Answer, ask};
use std::io;
unsafe extern "C" { fn system_directory(buffer: *mut u16, capacity: u32) -> u32; }
/// # Errors
/// When the call failed.
pub fn directory() -> io::Result<Vec<u16>> {
    ask(64, |buffer: &mut [u16]| {
        let capacity = u32::try_from(buffer.len()).unwrap_or(u32::MAX);
        // SAFETY: the pointer and the capacity describe `buffer`, and the capacity is never the larger.
        match unsafe { system_directory(buffer.as_mut_ptr(), capacity) } {
            0 => Answer::Failed(io::Error::other("system_directory")),
            n if n < capacity => Answer::Wrote(n as usize),
            n => Answer::Needs(n as usize),
        }
    })
}
