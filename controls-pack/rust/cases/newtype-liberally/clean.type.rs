use held::shapes::{Miles, trip};
#[must_use]
pub const fn far() -> f64 {
    trip(Miles::new(5.0))
}
