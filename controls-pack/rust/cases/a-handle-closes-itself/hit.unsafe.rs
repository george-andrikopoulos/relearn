#[cfg(unix)]
use std::os::fd::IntoRawFd as _;
#[cfg(windows)]
use std::os::windows::io::IntoRawHandle as _;
pub fn by_hand(fd: i32) {
    // SAFETY: wrong, an early return above would leak it and a second call closes it twice.
    let _status: i32 = unsafe { libc::close(fd) }; //~ clippy::disallowed_methods
}
#[cfg(unix)]
pub fn gives_up_ownership(f: std::fs::File) -> i32 { f.into_raw_fd() } //~? clippy::disallowed_methods
#[cfg(windows)]
pub fn gives_up_ownership(f: std::fs::File) -> *mut std::ffi::c_void { f.into_raw_handle() } //~? clippy::disallowed_methods
pub fn leaks(f: std::fs::File) {
    std::mem::forget(f); //~ clippy::mem_forget
}
