// A guard of dashmap locks a part of the map, and await_holding_lock does not know it.
pub async fn read(map: &dashmap::DashMap<u8, u8>) -> u8 {
    let Some(entry) = map.get(&1) else { return 0 }; //~ clippy::await_holding_invalid_type
    tokio::task::yield_now().await;
    *entry
}
