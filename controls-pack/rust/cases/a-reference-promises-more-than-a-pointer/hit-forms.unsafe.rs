#[must_use]
pub fn exclusive(p: &u8) -> &mut u8 { //~ clippy::mut_from_ref
    // SAFETY: wrong on purpose: the caller still has the shared one.
    unsafe { &mut *std::ptr::from_ref(p).cast_mut() } //~ invalid_reference_casting
}
#[must_use]
pub fn as_cast(p: &u8) -> *const u8 {
    p as *const u8 //~ clippy::ref_as_ptr
}
#[must_use]
pub fn of_a_place(p: &(u8, u8)) -> *const u8 {
    &p.1 as *const u8 //~ clippy::borrow_as_ptr
}
