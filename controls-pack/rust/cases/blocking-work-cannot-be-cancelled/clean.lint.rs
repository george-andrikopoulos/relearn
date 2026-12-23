use held::blocking::Blocking;
pub async fn hash(blocking: &Blocking) -> bool {
    blocking.run(|stop| while !stop.requested() {}).await.is_ok()
}
