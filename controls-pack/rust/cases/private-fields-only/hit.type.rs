use held::shapes::Miles;
#[must_use]
pub fn far(m: Miles) -> f64 {
    m.0 //~ E0616
}
