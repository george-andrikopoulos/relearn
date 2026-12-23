use held::numbers::Columns;
#[must_use]
pub fn left(width: Columns, used: Columns) -> Columns {
    width - used //~ E0369
}
