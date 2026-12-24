fn main() {
    let (mut me, _waker) = hot_path::wake::sleeper();
    assert_eq!(me.wait(|| Some(7)), 7);
}
