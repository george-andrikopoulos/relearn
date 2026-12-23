//~ want: E0369
use house_types::money::Money;
fn main() {
    let _third = Money::from_minor(1000) / 3; // no exact answer, so no operator
}
