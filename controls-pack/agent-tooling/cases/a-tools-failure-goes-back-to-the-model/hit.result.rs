//~ want: E0308
use agent_types::answer::Answer;
fn tool() -> Answer { Err("No such file".to_owned()) }
fn main() { let _ = tool(); }
