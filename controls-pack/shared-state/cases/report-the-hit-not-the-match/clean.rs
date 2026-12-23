use house_types::finding::Finding;
fn main() {
    assert_eq!(Finding::new("conf/app.xml", 12, "acme").to_string(), "conf/app.xml:12: 4 bytes");
    assert_eq!(Finding::new("src/ACME/a.rs", 1, "acme").to_string(), "(in the path itself, depth 3):1: 4 bytes");
}
