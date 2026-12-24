//~ want: E0277
use house_types::folder::Folder;
pub fn may_open(path: &str, mine: &Folder) -> bool { path.starts_with(mine) }
fn main() {}
