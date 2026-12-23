#[must_use]
pub struct Status(bool);
pub const fn publish() -> Status {
    Status(false)
}
#[must_use]
pub const fn caller() -> bool {
    publish().0
}
