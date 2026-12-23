#[allow(unused_imports, reason = "it guards: flatten() on Results does not compile")]
use held::results::NoLostErrors as _;
/// The iterator is a type parameter: its own bound comes first, so rustc sees one `flatten`.
pub fn generic(items: impl Iterator<Item = Result<u8, String>>) -> usize {
    items.flatten().count()
}
