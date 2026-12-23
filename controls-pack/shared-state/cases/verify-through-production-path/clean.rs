//~ stub: rusqlite
mod db {
    #[expect(clippy::disallowed_methods, reason = "the one opener; it sets foreign_keys on every connection")]
    pub fn open(path: &str) -> rusqlite::Connection {
        let c = rusqlite::Connection::open(path);
        c.pragma("foreign_keys", "ON");
        c
    }
}
fn main() {
    assert!(db::open(":memory:").has_foreign_keys());
}
