//~ want: clippy::disallowed_methods
fn main() -> std::io::Result<()> {
    std::fs::write("README.md", "generated")
}
