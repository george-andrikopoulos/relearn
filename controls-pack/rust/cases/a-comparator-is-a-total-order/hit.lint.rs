use std::cmp::Ordering;
pub fn sort(v: &mut [f64]) {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal)); //~ clippy::disallowed_methods
}
#[derive(PartialEq, Eq, Ord)] //~ clippy::derive_ord_xor_partial_ord
pub struct Backwards(u8);
impl PartialOrd for Backwards { //~ clippy::non_canonical_partial_ord_impl
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(other.0.cmp(&self.0))
    }
}
#[derive(Hash)] //~ clippy::derived_hash_with_manual_eq
pub struct ById(u8, u8);
impl PartialEq for ById {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}
