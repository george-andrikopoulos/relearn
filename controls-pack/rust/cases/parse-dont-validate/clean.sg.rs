#[derive(Deserialize)]
#[serde(try_from = "String")]
pub struct Host(String);
impl Host { pub fn parse(s: &str) -> Result<Self, HostError> { todo!() } }
#[derive(Deserialize)]
pub struct Label(String);
impl Slot { pub fn is_valid(&self) -> bool { true } }
