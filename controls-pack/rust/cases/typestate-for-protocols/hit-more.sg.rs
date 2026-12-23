impl Stream {
    fn body(&mut self) -> Result<Body, Error> {
        match self.state { State::Head => Err(Error::TooEarly), State::Body => self.read(), State::Done => return Err(Error::Late) } //~ stage-as-a-field
    }
    fn send(&mut self) { assert!(self.state == State::Established); } //~ stage-as-a-field
    fn line(&mut self) -> anyhow::Result<()> {
        if !self.is_connected() { //~ stage-as-a-field
            // too early
            anyhow::bail!("connect first");
        }
    }
}
