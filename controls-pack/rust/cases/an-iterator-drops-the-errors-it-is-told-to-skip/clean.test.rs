fn total(items: &[&str]) -> Result<i64, std::num::ParseIntError> { items.iter().map(|s| s.parse::<i64>()).sum() }
#[test]
fn a_bad_item_in_the_middle_is_heard() { assert!(total(&["1", "x", "3"]).is_err()); }
#[test]
fn split_keeps_both() {
    let (good, bad) = held::results::split(["1", "x", "3"].map(str::parse::<i64>)).into_parts();
    assert_eq!((good, bad.len()), (vec![1, 3], 1));
}
