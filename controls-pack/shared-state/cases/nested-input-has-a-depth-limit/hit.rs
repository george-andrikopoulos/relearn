//~ run: overflowed its stack
fn nesting(s: &[u8]) -> usize {
    match s.first() {
        Some(b'[') => nesting(std::hint::black_box(&s[1..])).saturating_add(1),
        _ => 0,
    }
}
fn main() {
    println!("{}", nesting(&vec![b'['; 5_000_000]));
}
