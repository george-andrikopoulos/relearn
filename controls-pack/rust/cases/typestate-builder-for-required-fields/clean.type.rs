use held::shapes::Server;
pub fn start() -> Server {
    Server::builder().host("a").build()
}
