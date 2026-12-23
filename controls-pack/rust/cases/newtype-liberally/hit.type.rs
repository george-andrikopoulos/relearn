use held::shapes::{Kilometers, trip};
#[must_use]
pub fn far() -> f64 {
    trip(Kilometers::new(5.0)) //~ E0308
}
