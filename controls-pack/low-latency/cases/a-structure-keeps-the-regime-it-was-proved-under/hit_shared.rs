use hot_path::mpsc::{Consumer, channel};
fn share<T: Sync>(_: &T) {}
fn main() {
    let (_tx, rx): (_, Consumer<u8>) = channel();
    share(&rx);
}
