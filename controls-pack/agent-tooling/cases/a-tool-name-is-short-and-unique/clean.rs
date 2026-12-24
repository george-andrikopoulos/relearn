use agent_types::name::{Limit, Names};
fn main() {
    let mut names = Names::new(Limit::new(64).expect("long enough"));
    let (a, b) = (names.add("a__b", "c").expect("new"), names.add("a", "b__c").expect("new"));
    assert_ne!(a, b);
    assert_eq!(names.find(b.as_str()), Some(("a", "b__c")));
}
