use house_types::folder::Folder;
fn main() {
    let top = if cfg!(windows) { "C:" } else { "" };
    let mine = Folder::new(format!("{top}/tenant1")).expect("a full path");
    assert!(mine.holds(format!("{top}/tenant1/a")) && !mine.holds(format!("{top}/tenant1234/a")));
}
