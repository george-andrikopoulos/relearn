use house_types::finding::Secret;
pub struct Db { pub host: String, pub password: Secret }
impl std::fmt::Debug for Db {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Db").field("host", &self.host).finish_non_exhaustive()
    }
}
fn main() {
    let db = Db { host: "db".into(), password: Secret::new("not-a-real-one".into()) };
    assert_eq!(format!("{db:?}"), "Db { host: \"db\", .. }");
    assert_eq!(db.password.expose().len(), 14); // for the call that signs in
}
