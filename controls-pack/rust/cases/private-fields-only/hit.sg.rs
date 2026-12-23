pub struct Port { pub number: u16 } //~ public-field
#[non_exhaustive]
pub struct Host(pub String); //~ public-field
struct Inner {
    pub(crate) len: usize, //~ public-field
}
