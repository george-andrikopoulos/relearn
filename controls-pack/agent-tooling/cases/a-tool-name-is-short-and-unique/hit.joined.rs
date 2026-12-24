//~ want: E0308
use agent_types::name::Name;
fn offer(_name: &Name) {}
fn main() { offer(&format!("{}__{}", "files", "read").chars().take(64).collect::<String>()); }
