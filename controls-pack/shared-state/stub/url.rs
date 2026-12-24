//! The type that the ban names, as in url 2: it prints its password.
pub struct Url(String);
impl Url {
    pub fn parse(text: &str) -> Result<Url, std::fmt::Error> { Ok(Url(text.to_owned())) }
}
impl std::fmt::Display for Url {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str(&self.0) }
}
