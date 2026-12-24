//~ want: E0277
use house_types::setting::Credential;
#[derive(Debug)]
pub struct Answer { pub mail: Credential } // the stored one, on its way out
fn main() {}
