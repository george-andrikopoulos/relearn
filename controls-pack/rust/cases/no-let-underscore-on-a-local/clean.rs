pub fn total(values: &[u32]) -> (u32, usize) {
    let skipped = values.iter().filter(|v| **v == 0).count();
    (values.iter().sum(), skipped)
}
