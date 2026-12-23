fn run(mode: u8, e: Error) {
    let _: u8 = mode; //~ let-underscore-local
    _ = e; //~ let-underscore-local
}
