//~ want: E0308
use agent_types::history::{Call, Turn};
fn main() {
    let call = Call::new("call-1", "list", serde_json::json!({}));
    let _turn = Turn::tools("I will look.", vec![call]); // it has no result
}
