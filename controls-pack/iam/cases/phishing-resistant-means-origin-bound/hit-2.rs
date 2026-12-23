// expect: E0423
use iam_controls::passkey::UserVerified;
fn administrate(_: &UserVerified) {}
pub fn after_totp() {
    administrate(&UserVerified(()));
}
fn main() {}
