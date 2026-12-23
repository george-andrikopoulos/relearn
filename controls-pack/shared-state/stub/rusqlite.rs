//! Stands in for the crate of the same name: only the lint's path matters, and the real one needs a C compiler.
use std::cell::Cell;
pub struct Connection(Cell<bool>);
impl Connection {
    pub fn open(_path: &str) -> Self { Self(Cell::new(false)) }
    pub fn open_in_memory() -> Self { Self(Cell::new(false)) }
    pub fn pragma(&self, name: &str, value: &str) { self.0.set(name == "foreign_keys" && value == "ON"); }
    pub fn has_foreign_keys(&self) -> bool { self.0.get() }
}
