use agent_types::args::{Refused, Stop, Whole};
#[derive(Debug, serde::Deserialize)]
struct Remove { path: String }
fn remove(args: Whole<Remove>) -> String { args.into_inner().path }
fn main() {
    assert!(matches!(Whole::<Remove>::parse("{\"path\": \"/srv", Stop::ToolUse), Err(Refused::NotJson(_))));
    assert_eq!(remove(Whole::parse("{\"path\": \"/srv\"}", Stop::ToolUse).expect("whole")), "/srv");
}
