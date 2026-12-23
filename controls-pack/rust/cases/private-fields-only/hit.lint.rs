pub struct Mixed {
    pub number: u16,
    seen: bool, //~ clippy::partial_pub_fields
}
pub struct Port { //~ clippy::exhaustive_structs
    pub number: u16,
}
