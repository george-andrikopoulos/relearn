use std::sync::{Arc, Mutex};
pub async fn add(sessions: Arc<Mutex<Vec<u8>>>) { //~ clippy::disallowed_types
    let mut guard = sessions.lock().unwrap_or_else(std::sync::PoisonError::into_inner); //~ clippy::await_holding_lock
    tokio::task::yield_now().await;
    guard.push(1);
}
pub type Shared = tokio::sync::Mutex<u8>; //~ clippy::disallowed_types
