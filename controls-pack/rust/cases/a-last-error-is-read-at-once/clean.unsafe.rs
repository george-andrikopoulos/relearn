use held_ffi::{call::MinusOneFails, os_call};
unsafe extern "C" { fn flush(handle: i32) -> i32; }
/// # Errors
/// The one of the failed call.
pub fn close(handle: i32) -> std::io::Result<()> {
    // SAFETY: any number is allowed.
    let answer = unsafe { os_call!(MinusOneFails, flush(handle)) };
    if answer.is_err() {
        eprintln!("flush failed");
    }
    answer.map(|_written| ())
}
