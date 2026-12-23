use held::shapes::Miles;
#[must_use]
pub const fn far(m: Miles) -> f64 {
    held::shapes::trip(m)
}
