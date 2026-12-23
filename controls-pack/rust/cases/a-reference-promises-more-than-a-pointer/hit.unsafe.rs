pub fn write(x: &u32) {
    // SAFETY: wrong, nobody may write through a shared reference.
    unsafe { *std::ptr::from_ref(x).cast_mut() = 1 }; //~ invalid_reference_casting
}
static mut COUNT: u32 = 0;
#[must_use]
pub fn count() -> u32 {
    // SAFETY: wrong, another thread may be writing.
    let count = unsafe { &COUNT }; //~ static_mut_refs
    *count
}
#[must_use]
pub fn aligned(bytes: &[u8; 8]) -> *const u32 {
    bytes.as_ptr().cast::<u8>().cast::<u32>() //~ clippy::cast_ptr_alignment
}
pub struct Name(Box<[u8; 4]>);
impl Name {
    #[must_use]
    pub fn bytes<'a>(&self) -> &'a [u8] {
        let p: *const [u8; 4] = &raw const *self.0;
        // SAFETY: wrong, the lifetime is invented. Only Miri and a compile test see this one.
        unsafe { &*p }
    }
}
