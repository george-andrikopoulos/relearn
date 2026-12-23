pub struct Port {
    number: u16,
}
impl Port {
    #[must_use]
    pub const fn number(&self) -> u16 {
        self.number
    }
}
