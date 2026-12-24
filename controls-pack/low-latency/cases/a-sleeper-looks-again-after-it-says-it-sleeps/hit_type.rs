fn main() {
    let (mut me, _waker) = hot_path::wake::sleeper();
    me.wait();
}
