//~ want: E0382
use house_types::depth::{Level, TooDeep};
pub fn pair(s: &[u8], level: Level) -> Result<(), TooDeep> {
    if s.is_empty() { return Ok(()); }
    pair(&s[1..], level)?;
    pair(&s[1..], level) // the same level twice
}
fn main() {}
