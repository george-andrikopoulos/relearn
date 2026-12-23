fn read(items: &[&str], mut r: impl Read) -> Result<(), Error> {
    let a = items.iter().map(|s| s.parse::<i64>()).collect::<Result<Vec<_>, _>>()?;
    let b = lists.iter().flatten().count();
    let c = items.iter().filter_map(|s| s.strip_prefix("x")).count();
    loop { match r.read(&mut buf)? { 0 => break, n => use_it(n) } }
    while let Ok(m) = channel.try_recv() { handle(m); }
}
