//~ want: E0308
use agent_types::command::Approved;
fn run(command: &Approved) { let _ = command.start(); }
fn main() {
    let line = "git status && rm -r x";
    if line.starts_with("git status") { run(line); }
}
