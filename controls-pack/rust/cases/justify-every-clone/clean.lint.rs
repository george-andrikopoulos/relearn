use std::sync::Arc;
#[must_use]
pub fn twice(v: &Arc<u8>) -> Arc<u8> {
    Arc::clone(v)
}
