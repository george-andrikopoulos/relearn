// The decision as a line that the compiler reads. This one says "never" about a type that is Send.
pub struct Window(u32);
held_ffi::never_send!(Window); //~ E0283
pub struct Buffer(*mut u8);
const _: () = held_ffi::threads::is_send::<Buffer>(); //~ E0277
