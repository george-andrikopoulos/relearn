pub enum Create { Yes, No }
#[must_use]
pub const fn start(create: &Create, force: bool) -> bool {
    matches!(create, Create::Yes) && force
}
