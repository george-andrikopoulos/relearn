pub struct Mine;
impl held::shapes::UnitKind for Mine { //~ E0277
    fn suffix() -> &'static str {
        ".mine"
    }
}
