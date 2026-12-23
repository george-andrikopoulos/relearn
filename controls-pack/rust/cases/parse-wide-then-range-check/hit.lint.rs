#[must_use]
pub const fn port(n: i64) -> u16 {
    n as u16 //~ clippy::cast_possible_truncation clippy::cast_sign_loss
}
#[must_use]
pub const fn signed(n: u32) -> i32 {
    n as i32 //~ clippy::cast_possible_wrap
}
