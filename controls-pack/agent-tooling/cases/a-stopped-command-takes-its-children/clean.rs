use agent_types::command::Approved;
use std::time::Duration;
fn main() -> std::io::Result<()> {
    let slow: &[&str] = if cfg!(windows) { &["ping", "-n", "30", "127.0.0.1"] } else { &["sleep", "30"] };
    let command = Approved::by_the_user(slow.iter().map(|w| (*w).to_owned()).collect()).expect("a program");
    assert!(command.start()?.finish(Duration::from_millis(50))?.is_none()); // the group was stopped
    Ok(())
}
