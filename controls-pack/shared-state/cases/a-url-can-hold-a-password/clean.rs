use house_types::address::Address;
fn main() {
    let db = Address::new("postgres://app:p@ss@db.example/shop");
    assert_eq!(format!("no answer from {db}"), "no answer from postgres://db.example");
}
