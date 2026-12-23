use house_types::depth::{Level, TooDeep};
fn nesting(s: &[u8], level: Level) -> Result<usize, TooDeep> {
    match s.first() {
        Some(b'[') => nesting(&s[1..], level.below()?).map(|n| n.saturating_add(1)),
        _ => Ok(0),
    }
}
fn main() {
    assert_eq!(nesting(&vec![b'['; 5_000_000], Level::with_limit(64)), Err(TooDeep { limit: 64 }));
}
