use house_types::counted::Pool;
fn main() {
    let pool = Pool::new();
    pool.push(pool.count("conn"));
    assert_eq!(pool.len(), 1);
    drop(pool.pop());
    assert_eq!(pool.len(), 0);
}
