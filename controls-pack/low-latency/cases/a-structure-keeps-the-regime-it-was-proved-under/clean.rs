use hot_path::mpsc::{Pop, channel};
fn main() {
    let (tx, mut rx) = channel();
    let other = tx.clone();
    let t = std::thread::spawn(move || other.push(1));
    tx.push(2);
    t.join().expect("the producer does not panic");
    let mut sum = 0;
    loop {
        match rx.pop() {
            Pop::Item(v) => sum += v,
            Pop::Retry => std::hint::spin_loop(),
            Pop::Empty => break,
        }
    }
    assert_eq!(sum, 3);
}
