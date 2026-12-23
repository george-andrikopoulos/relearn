#[repr(C)]
pub struct RawReply { kind: u32, length: u32 }
const _: () = assert!(size_of::<RawReply>() == 8 && std::mem::offset_of!(RawReply, length) == 4);
unsafe extern "C" { fn ask(reply: *mut RawReply) -> i32; }
#[derive(Debug)]
pub enum Kind { Open, Closed }
/// The number that arrived is no kind.
#[derive(Debug)]
pub struct UnknownKind(u32);
/// # Errors
/// When the other side sent a number that is no kind.
pub fn kind() -> Result<(Kind, u32), UnknownKind> {
    let mut reply = RawReply { kind: 0, length: 0 };
    // SAFETY: `reply` is valid for writes for the whole call.
    let _status: i32 = unsafe { ask(&raw mut reply) };
    match reply.kind {
        0 => Ok((Kind::Open, reply.length)),
        1 => Ok((Kind::Closed, reply.length)),
        other => Err(UnknownKind(other)),
    }
}
