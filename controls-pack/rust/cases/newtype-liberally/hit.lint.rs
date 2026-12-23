pub fn start(create: bool, force: bool) { //~ clippy::fn_params_excessive_bools
    assert!(create || force);
}
