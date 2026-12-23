// The test that a binding ships: the wrong use of its safe method must not compile.
pub struct Name(Box<[u8; 4]>);
impl Name {
    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        let p: *const [u8; 4] = &raw const *self.0;
        // SAFETY: `p` points into self.0, and the signature ties the answer to `self`.
        unsafe { &*p }
    }
}
#[must_use]
pub fn outlives() -> u8 {
    let bytes = {
        let name = Name(Box::new([1; 4]));
        name.bytes() //~ E0597
    };
    bytes.first().copied().unwrap_or(0)
}
