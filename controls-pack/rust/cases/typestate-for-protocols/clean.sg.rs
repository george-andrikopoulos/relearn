impl Connection<Authenticated> {
    pub fn send(&mut self, m: &[u8]) -> Result<(), Error> {
        if m.is_empty() { return Err(Error::Empty); }
        self.write(m)
    }
}
