use held::numbers::Columns;
#[must_use]
pub const fn left(width: Columns, used: Columns) -> Columns {
    width.left_after(used)
}
