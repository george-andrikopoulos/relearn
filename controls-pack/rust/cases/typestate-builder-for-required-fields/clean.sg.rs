impl ServerBuilder<Present> {
    pub fn build(self) -> io::Result<Server> {
        Ok(Server { listener: TcpListener::bind(self.address)? })
    }
}
