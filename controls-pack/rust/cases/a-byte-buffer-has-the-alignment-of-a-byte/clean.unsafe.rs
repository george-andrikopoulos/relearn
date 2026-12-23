use zerocopy::{FromBytes, Immutable, KnownLayout};
#[derive(Clone, Copy, FromBytes, Immutable, KnownLayout)]
#[repr(C)]
pub struct Rec { len: u32, id: u32 }
#[must_use]
pub fn copied(b: &[u8]) -> Option<Rec> {
    Rec::read_from_prefix(b).ok().map(|(rec, _rest)| rec)
}
/// `None` at an address that does not fit.
#[must_use]
pub fn borrowed(b: &[u8]) -> Option<&Rec> {
    Rec::ref_from_bytes(b).ok()
}
