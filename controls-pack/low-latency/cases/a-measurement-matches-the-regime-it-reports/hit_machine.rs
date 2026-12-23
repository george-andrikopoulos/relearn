use hot_path::machine::Ready;
use std::path::Path;
fn main() {
    Ready::check(Path::new(&std::env::args().nth(1).expect("a root")), 3).expect("this machine can produce the number");
}
