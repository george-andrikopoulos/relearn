impl Connection {
    pub fn send(&mut self, m: &[u8]) -> Result<(), Error> {
        if self.state != State::Authenticated {
            return Err(Error::NotReady); //^ stage-as-a-field
        }
        if !self.connected { return Err(Error::Closed); } //~ stage-as-a-field
        self.write(m)
    }
}
