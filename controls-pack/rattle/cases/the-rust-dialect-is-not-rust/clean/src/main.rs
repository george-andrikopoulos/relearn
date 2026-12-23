struct T(&'static str);
impl Drop for T { fn drop(&mut self) { println!("drop {}", self.0); } }
impl T { fn value(&self) -> u8 { 0 } }
fn f() -> u8 { let _local = T("local"); T("temporary").value() }
fn main() { f(); }
