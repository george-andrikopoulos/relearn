fn main() {
    drop(sql_controls::Db::open("t".as_ref(), &[]).unwrap());
}
