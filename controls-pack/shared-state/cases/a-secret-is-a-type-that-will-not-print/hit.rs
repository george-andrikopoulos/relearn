//~ want: E0277
use house_types::finding::Secret;
#[derive(Debug)]
pub struct Db { pub host: String, pub password: Secret }
fn main() {}
