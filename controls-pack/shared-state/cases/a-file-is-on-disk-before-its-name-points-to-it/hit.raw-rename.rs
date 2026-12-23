//~ want: clippy::disallowed_methods
fn main() -> std::io::Result<()> {
    std::fs::rename("data.tmp", "data")
}
