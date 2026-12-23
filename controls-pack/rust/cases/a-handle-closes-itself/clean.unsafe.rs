#[cfg(unix)]
use std::os::fd::{FromRawFd as _, OwnedFd};
/// # Safety
/// `raw` was just returned by the system, is open, and nobody else owns it.
#[cfg(unix)]
#[must_use]
pub unsafe fn own(raw: i32) -> Option<OwnedFd> {
    // SAFETY: the caller promises that it is open and ours; -1 is the failure of this call.
    (raw != -1).then(|| unsafe { OwnedFd::from_raw_fd(raw) })
}
#[cfg(windows)]
use std::os::windows::io::{FromRawHandle as _, OwnedHandle};
/// # Safety
/// `raw` was just returned by the system, is open, and nobody else owns it.
#[cfg(windows)]
#[must_use]
pub unsafe fn own(raw: *mut std::ffi::c_void) -> Option<OwnedHandle> {
    // SAFETY: the caller promises that it is open and ours; null is the failure of this call.
    (!raw.is_null()).then(|| unsafe { OwnedHandle::from_raw_handle(raw) })
}
