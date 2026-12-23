#[derive(PartialEq, Eq, PartialOrd, Ord)]
pub struct Rank(u8);
pub fn sort(v: &mut [f64], ranks: &mut [Rank]) {
    v.sort_by(f64::total_cmp);
    ranks.sort();
}
