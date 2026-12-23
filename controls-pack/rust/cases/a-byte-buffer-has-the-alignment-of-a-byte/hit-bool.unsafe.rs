use zerocopy::{FromBytes, Immutable, KnownLayout};
#[derive(FromBytes, Immutable, KnownLayout)] //~ E0277
#[repr(C)]
/// A byte of 2 is no bool, so the type cannot be read from bytes.
pub struct Rec { len: u32, done: bool }
