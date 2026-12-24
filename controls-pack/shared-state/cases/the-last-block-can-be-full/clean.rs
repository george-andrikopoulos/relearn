use house_types::progress::blocks;
fn main() {
    let four = 4.try_into().expect("not zero");
    let lengths = |len| blocks(len, four).map(|b| b.len()).collect::<Vec<_>>();
    assert_eq!((lengths(7), lengths(8), lengths(0)), (vec![4, 3], vec![4, 4], vec![]));
}
