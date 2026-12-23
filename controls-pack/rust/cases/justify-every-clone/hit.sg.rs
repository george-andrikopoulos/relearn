fn start(config: &Config) {
    run(config.clone()); //~ clone-without-reason
    let mine = config.clone(); //~ clone-without-reason
}
