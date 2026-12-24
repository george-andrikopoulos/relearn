use agent_types::{answer::{Answer, Clip}, history::{Call, History, NotRun, Turn}};
fn main() {
    let new = |id: &str| Call::new(id, "list", serde_json::json!({}));
    let both = vec![new("1").answered(Answer::done("a.txt", Clip::DEFAULT)), new("2").not_run(NotRun::Refused)];
    let mut h = History::default();
    h.push(Turn::User("look".into()));
    h.push(Turn::tools("", both).expect("two calls"));
    let sent = h.last(1).messages();
    assert_eq!(sent[0]["content"].as_array().map(Vec::len), sent[1]["content"].as_array().map(Vec::len));
}
