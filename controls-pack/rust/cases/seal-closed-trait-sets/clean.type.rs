#[must_use]
pub fn suffix() -> &'static str {
    <held::shapes::Service as held::shapes::UnitKind>::suffix()
}
