use std::sync::Arc;
#[must_use]
pub fn twice(v: &Arc<u8>) -> Arc<u8> {
    v.clone() //~ clippy::clone_on_ref_ptr
}
#[must_use]
pub fn last_use() -> usize {
    let v = vec![1, 2];
    let w = v.clone(); //~ clippy::redundant_clone
    w.len()
}
