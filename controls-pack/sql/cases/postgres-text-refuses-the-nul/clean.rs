fn store(_: &sql_controls::DbText) {}
fn main() {
    let body: String = std::env::args().collect();
    store(&sql_controls::DbText::cleaned(&body));
}
