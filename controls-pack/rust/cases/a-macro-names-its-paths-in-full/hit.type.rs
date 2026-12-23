// A hostile caller: it has a Result, a core and a std of its own. A macro under test is called here.
#![no_implicit_prelude]
macro_rules! first {
    ($e:expr) => {
        Some(1).or($e.ok()) //~ E0425
    };
}
pub enum Result {}
pub mod core {}
pub mod std {}
#[must_use]
pub fn call() -> ::core::option::Option<i32> {
    first!(::core::result::Result::Ok::<i32, ()>(1))
}
