use held::blocking::Blocking;
pub async fn hash(blocking: &Blocking) -> bool {
    blocking.run(|| ()).await.is_ok() //~ E0593
}
