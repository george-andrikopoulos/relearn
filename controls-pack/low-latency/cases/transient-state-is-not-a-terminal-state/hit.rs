use hot_path::mpsc::{Pop, channel};
fn main() {
    let (_tx, mut rx) = channel::<u8>();
    match rx.pop() {
        Pop::Item(v) => println!("{v}"),
        Pop::Empty => std::thread::yield_now(),
    }
}
