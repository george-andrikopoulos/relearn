//~ want: clippy::disallowed_methods
fn stop(child: &mut std::process::Child) -> std::io::Result<()> { child.kill() } // what it started runs on
fn main() { let _ = stop; }
