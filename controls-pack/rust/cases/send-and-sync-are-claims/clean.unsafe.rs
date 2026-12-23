use std::marker::PhantomData;
/// Belongs to the thread that made it.
pub struct Window(PhantomData<*const ()>);
held_ffi::never_send!(Window);
/// One owner of one allocation.
pub struct Buffer<T>(Box<T>);
const _: () = held_ffi::threads::is_send::<Buffer<u8>>();
const _: () = held_ffi::threads::is_sync::<Buffer<u8>>();
