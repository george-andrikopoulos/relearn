//! fails: nobody heard
fn total(items: &[&str]) -> Result<i64, std::num::ParseIntError> { Ok(items.iter().flat_map(|s| s.parse::<i64>()).sum()) }
#[test]
fn a_bad_item_in_the_middle_is_heard() { assert!(total(&["1", "x", "3"]).is_err(), "nobody heard"); }
