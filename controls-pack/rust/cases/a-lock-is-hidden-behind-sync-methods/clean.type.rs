use held::locked::Locked;
pub async fn add(sessions: &Locked<Vec<u8>>) {
    let count = sessions.with(|all| all.len());
    tokio::task::yield_now().await;
    sessions.with(|all| all.push(u8::from(count > 0)));
}
