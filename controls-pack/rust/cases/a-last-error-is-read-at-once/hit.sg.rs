unsafe extern "C" { fn flush(handle: i32) -> i32; }
/// # Errors
/// The wrong one: the log line may have replaced it.
pub fn close(handle: i32) -> std::io::Result<()> {
    // SAFETY: any number is allowed.
    let answer = unsafe { flush(handle) };
    if answer == -1 {
        eprintln!("flush failed");
        return Err(std::io::Error::last_os_error()); //~ last-error-by-hand
    }
    Ok(())
}
