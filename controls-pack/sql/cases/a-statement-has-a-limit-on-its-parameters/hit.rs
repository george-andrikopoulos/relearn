// expect: E0716
fn main() {
    let marks = vec!["?"; 70_000].join(",");
    let mut db = sql_controls::Db::open("t".as_ref(), &[]).unwrap();
    let _: i64 = db.read(|r| r.one(&format!("SELECT v FROM p WHERE id IN ({marks})"), [])).unwrap();
}
