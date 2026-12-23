pub struct Reply { kind: u8, length: u32 }
unsafe extern "C" { fn ask(reply: *mut Reply) -> i32; } //~ improper_ctypes
#[must_use]
pub fn length(reply: &Reply) -> u32 { reply.length.max(u32::from(reply.kind)) }
/// # Safety
/// `reply` is valid for writes.
#[must_use]
pub unsafe fn call(reply: *mut Reply) -> i32 {
    // SAFETY: the caller promises it.
    unsafe { ask(reply) }
}
pub extern "C" fn on_reply(name: &str) { //~ improper_ctypes_definitions
    assert!(!name.is_empty());
}
