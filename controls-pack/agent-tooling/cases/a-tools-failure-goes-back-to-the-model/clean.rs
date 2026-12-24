use agent_types::answer::{Answer, Clip, Heard};
fn tool() -> Answer { Answer::failed("No file src/man.rs. Did you mean src/main.rs?", Clip::DEFAULT) }
fn main() { assert!(matches!(Heard::from_mcp(&tool().to_mcp()), Heard::Failed(t) if t.contains("main.rs"))); }
