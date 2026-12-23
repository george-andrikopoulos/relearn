// expect: clippy::let_underscore_must_use
fn main() {
    let mut db = sql_controls::Db::open("t".as_ref(), &[]).unwrap();
    db.write(|w| { let _ = w.write("UPDATE p SET v = 1 WHERE id = 1", [])?; Ok(()) }).unwrap();
}
