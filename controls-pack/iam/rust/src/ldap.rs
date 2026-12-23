//! R:an-ldap-bind-needs-a-password, R:text-in-an-ldap-filter-is-escaped
/// A password that is there. Let the one function that binds take it.
pub struct BindPassword(String);
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
#[error("an empty password is an anonymous bind")]
pub struct Empty;
impl BindPassword {
    /// Looks at the text that will be sent. Nothing trims it afterwards.
    pub fn parse(text: String) -> Result<Self, Empty> {
        if text.trim_matches(|c: char| c.is_whitespace() || c == '\0').is_empty() { Err(Empty) } else { Ok(Self(text)) }
    }
    /// For the bind request, as it is: a password is never escaped.
    #[must_use]
    pub fn to_send(&self) -> &str {
        &self.0
    }
}

/// A search filter. Its shape comes from this program, and each value is escaped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Filter(String);
impl Filter {
    #[must_use]
    pub fn equals(attribute: &'static str, value: &str) -> Self {
        let mut out = format!("({attribute}=");
        for c in value.chars() {
            match c {
                '*' | '(' | ')' | '\\' | '\0' => out.push_str(&format!("\\{:02x}", u32::from(c))),
                _ => out.push(c),
            }
        }
        out.push(')');
        Self(out)
    }
    #[must_use]
    pub fn all(of: &[Self]) -> Self {
        Self(format!("(&{})", of.iter().map(|f| f.0.as_str()).collect::<String>()))
    }
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
