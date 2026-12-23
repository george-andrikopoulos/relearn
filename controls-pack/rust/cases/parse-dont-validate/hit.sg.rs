pub fn is_valid_port(p: u32) -> bool { p < 65536 } //~ bool-validator
fn validate_host(s: &str) -> Result<(), HostError> { todo!() } //~ bool-validator
#[derive(Deserialize)]
pub struct Host(String); //~ deserialize-skips-the-constructor
impl Host { pub fn parse(s: &str) -> Result<Self, HostError> { todo!() } }
