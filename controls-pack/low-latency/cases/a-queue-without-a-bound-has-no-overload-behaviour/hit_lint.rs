#![deny(clippy::disallowed_methods)]
fn main() {
    let (tx, rx) = std::sync::mpsc::channel();
    let _ = tx.send(1u8);
    drop(rx);
}
