fn main() {
    let mut db = sql_controls::Db::open("t".as_ref(), &[]).unwrap();
    db.write(|w| w.write("INSERT INTO c VALUES (99)", [])?.exactly(1)).unwrap();
}
