//~ want: E0308
use house_types::address::Address;
pub fn log(line: &str) { eprintln!("{line}"); }
fn main() { log(&Address::new("postgres://app:pw@db.example/shop")); }
