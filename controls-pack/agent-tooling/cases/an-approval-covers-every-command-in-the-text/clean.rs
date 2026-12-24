use agent_types::command::{Allow, Approved, Verdict};
fn judge(line: &str) -> Option<Approved> {
    match Allow::default().command(&["git", "status"], &["--short"]).judge(line) {
        Verdict::Run(command) => Some(command),
        Verdict::Ask(_) => None,
    }
}
fn main() {
    assert!(judge("git status --short").is_some());
    assert!(judge("git status && rm -r x").is_none() && judge("git status \nrm -r x").is_none());
}
