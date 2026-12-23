pub fn total(values: &[u32]) -> u32 {
    let skipped = values.iter().filter(|v| **v == 0).count();
    let _ = skipped;
    values.iter().sum()
}
