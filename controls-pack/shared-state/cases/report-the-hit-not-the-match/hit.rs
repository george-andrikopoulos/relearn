//~ want: E0277
use house_types::finding::Secret;
fn main() {
    let token = Secret::new(String::from("not-a-real-one"));
    println!("using {token:?}"); // Secret has no Debug and no Display
}
