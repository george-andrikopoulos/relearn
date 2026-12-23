#[must_use]
pub fn first(o: Option<u8>) -> u8 {
    o.unwrap_or_default()
}
#[must_use]
pub fn one() -> std::num::NonZeroU8 {
    #[expect(clippy::expect_used, reason = "1 is not 0")]
    std::num::NonZeroU8::new(1).expect("1 is not 0")
}
