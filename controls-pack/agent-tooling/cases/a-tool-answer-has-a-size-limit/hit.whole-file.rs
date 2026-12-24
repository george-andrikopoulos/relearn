//~ want: E0308
use agent_types::answer::Answer;
fn read() -> Answer { "x".repeat(9_000_000) }
fn main() { let _ = read(); }
