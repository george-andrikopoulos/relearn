//~ want: E0308
use house_types::counted::Pool;
fn main() {
    let pool = Pool::new();
    pool.push("conn"); // others can take it before anybody counted it
}
