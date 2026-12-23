#![deny(clippy::wildcard_enum_match_arm)]
use hot_path::mpsc::{Pop, channel};
fn main() {
    let (_tx, mut rx) = channel::<u8>();
    match rx.pop() {
        Pop::Item(v) => println!("{v}"),
        _ => std::thread::park(), // sleeps beside an item that is half published
    }
}
