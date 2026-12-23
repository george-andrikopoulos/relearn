use held::locked::Locked;
pub fn guard_leaves(sessions: &Locked<Vec<u8>>) {
    let inside: &mut Vec<u8> = sessions.with(|all| all); //~ error
    inside.push(1);
}
pub async fn waits(sessions: &Locked<Vec<u8>>) {
    sessions.with(|all| async { tokio::task::yield_now().await; all.push(1); }).await; //~ error
}
pub async fn waits_inside(sessions: &Locked<Vec<u8>>) {
    sessions.with(|all| { tokio::task::yield_now().await; all.push(1); }); //~ E0728
}
