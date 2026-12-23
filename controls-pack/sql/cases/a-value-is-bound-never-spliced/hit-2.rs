// expect: clippy::disallowed_methods
fn main() {
    let id = std::env::args().nth(1).unwrap();
    let mut db = sql_controls::Db::open("t".as_ref(), &[]).unwrap();
    let _: i64 = db.read(|r| r.one(format!("SELECT v FROM p WHERE id = {id}").leak(), [])).unwrap();
}
