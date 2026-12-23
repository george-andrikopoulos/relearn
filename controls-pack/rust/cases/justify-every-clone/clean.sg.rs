fn start(config: &Config, count: &Arc<u8>) {
    // the thread outlives this call
    run(config.clone());
    let mine = config.clone(); // changed below
    let both = Arc::clone(&count);
}
#[cfg(test)]
mod tests {
    fn a() { let x = y.clone(); }
}
