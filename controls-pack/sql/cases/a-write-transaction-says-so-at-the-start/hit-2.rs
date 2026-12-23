// expect: clippy::disallowed_methods
fn main() {
    let mut c: rusqlite::Connection = todo!();
    #[allow(unreachable_code)]
    let tx = c.transaction().unwrap();
    tx.commit().unwrap();
}
