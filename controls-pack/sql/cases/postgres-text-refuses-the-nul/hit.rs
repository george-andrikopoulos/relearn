// expect: E0308
fn store(_: &sql_controls::DbText) {}
fn main() {
    let body: String = std::env::args().collect();
    store(&body);
}
