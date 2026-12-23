//~ want: E0308
use house_types::money::Money;
fn main() {
    let _m = Money::from_minor(19.99);
}
