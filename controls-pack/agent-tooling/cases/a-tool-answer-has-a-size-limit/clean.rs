use agent_types::answer::{Answer, Clip};
fn read() -> Answer { Answer::done("\"x\"\n".repeat(900_000), Clip::DEFAULT) }
fn main() {
    let sent = read().to_mcp().to_string();
    assert!(sent.len() < 51_000 && sent.contains("truncated"));
}
