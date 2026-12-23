mod inner {
    pub fn helper() {} //~ unreachable_pub
}
pub fn api() {
    inner::helper();
}
