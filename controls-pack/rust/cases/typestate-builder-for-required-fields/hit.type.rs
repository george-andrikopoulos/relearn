use held::shapes::Server;
pub fn start() -> Server {
    Server::builder().build() //~ E0599
}
