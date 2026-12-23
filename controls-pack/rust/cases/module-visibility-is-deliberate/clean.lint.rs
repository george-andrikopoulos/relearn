mod inner {
    pub(crate) fn helper() {}
}
pub fn api() {
    inner::helper();
}
