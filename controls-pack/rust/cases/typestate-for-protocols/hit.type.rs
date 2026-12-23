use held::shapes::Connection;
#[must_use]
pub fn too_early() -> usize {
    Connection::open().send(b"x") //~ E0599
}
pub fn twice() {
    let connection = Connection::open();
    drop(connection.authenticate());
    drop(connection.authenticate()); //~ E0382
}
