//~ want: E0308
use agent_types::args::Whole;
#[derive(serde::Deserialize, Default)]
struct Remove { path: String }
fn remove(args: Whole<Remove>) -> String { args.into_inner().path }
fn main() {
    let args: Remove = serde_json::from_str("{\"path\": \"/srv").unwrap_or_default();
    remove(args); // nobody chose these
}
