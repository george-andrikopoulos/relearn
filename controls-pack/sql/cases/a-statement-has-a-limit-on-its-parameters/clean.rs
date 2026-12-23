fn main() {
    let ids = sql_controls::IdList::new(&[1, 2]);
    let mut db = sql_controls::Db::open("t".as_ref(), &[]).unwrap();
    let _: i64 = db.read(|r| r.one("SELECT v FROM p WHERE id IN (SELECT value FROM json_each(?1))", [ids])).unwrap();
}
