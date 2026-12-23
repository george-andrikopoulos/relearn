// expect: clippy::disallowed_methods
fn main() {
    let c = rusqlite::Connection::open("t").unwrap();
    c.execute("INSERT INTO c VALUES (99)", []).unwrap();
}
