//~ want: E0308
use house_types::progress::blocks;
fn main() { let _ = blocks(8, 4).count(); } // a size that nobody checked: it could be 0
