impl ServerBuilder {
    pub fn build(self) -> Result<Server, BuildError> {
        let host = self.host.ok_or(BuildError::NoHost)?; //~ missing-field-found-in-build
        let port = self.port.expect("port is set"); //~ missing-field-found-in-build
        Ok(Server { host, port })
    }
}
