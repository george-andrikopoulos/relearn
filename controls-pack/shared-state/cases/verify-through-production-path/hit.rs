//~ stub: rusqlite
//~ want: clippy::disallowed_methods
fn main() {
    let _db = rusqlite::Connection::open_in_memory(); // a test's own connection, without the setting
}
