#![no_implicit_prelude]
pub enum Result {}
pub mod core {}
pub mod std {}
#[must_use]
pub fn call() -> ::core::option::Option<i32> {
    ::held::first_ok!(::core::result::Result::Ok::<i32, ()>(1))
}
