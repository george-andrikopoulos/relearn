#[repr(C)]
pub struct Reply { kind: u8, length: u32 }
#[must_use]
pub const fn length(reply: &Reply) -> u32 { if reply.kind == 0 { 0 } else { reply.length } }
const _: () = assert!(size_of::<Reply>() == 5); //~ E0080
#[repr(C, packed)]
pub struct Packed { kind: u8, length: u32 }
#[must_use]
pub const fn field(p: &Packed) -> &u32 { if p.kind == 0 { &0 } else { &p.length } } //~ E0793
