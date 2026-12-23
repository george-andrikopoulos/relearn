use hot_path::mpsc::{Pop, channel};
fn main() {
    let (tx, mut rx) = channel();
    tx.push(1);
    let mut second = rx.clone(); // a second consumer
    let t = std::thread::spawn(move || matches!(second.pop(), Pop::Item(1)));
    let _ = (rx.pop(), t.join());
}
