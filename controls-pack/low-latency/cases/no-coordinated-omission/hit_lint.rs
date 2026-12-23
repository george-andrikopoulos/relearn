#![deny(clippy::disallowed_methods)]
fn main() {
    let sent = std::time::Instant::now();
    println!("{:?}", sent.elapsed());
}
