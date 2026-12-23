// expect: clippy::disallowed_methods
fn main() {
    drop(rusqlite::Connection::open("t").unwrap());
}
