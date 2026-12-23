use held::shapes::Connection;
#[must_use]
pub const fn in_order() -> usize {
    let mut connection = Connection::open().authenticate();
    connection.send(b"x")
}
