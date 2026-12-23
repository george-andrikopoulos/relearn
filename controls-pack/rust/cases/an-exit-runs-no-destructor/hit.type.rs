use held::output::Exit;
/// With the type, a function cannot end the program and say nothing: it has to return how.
pub const fn run(failed: bool) -> Exit {
    if failed {
        return 3; //~ E0308
    }
    Exit::Done
}
