pub enum Job { Running, Done, Failed(String) }
fn main() {
    let j = Job::Failed(String::from("no space"));
    assert!(matches!(j, Job::Failed(why) if !why.is_empty()));
}
