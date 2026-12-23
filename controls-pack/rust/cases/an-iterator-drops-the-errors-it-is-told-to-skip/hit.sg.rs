fn read(items: &[&str], mut r: impl Read, dir: ReadDir) {
    let a = items.iter().filter_map(|s| s.parse::<i64>().ok()).sum::<i64>(); //~ lost-error
    let b = dir.filter_map(Result::ok).count(); //~ lost-error
    let c = items.iter().flat_map(|s| s.parse::<i64>()).sum::<i64>(); //~ lost-error
    while let Ok(n) = r.read(&mut buf) { if n == 0 { break; } } //~ lost-error
    let d = std::fs::read_dir(dir)?.flatten().count(); //~ lost-error
    let e = items.iter().map(|s| s.parse::<i64>()).flatten(); //~ lost-error
    let f = reader.lines().flatten(); //~ lost-error
}
