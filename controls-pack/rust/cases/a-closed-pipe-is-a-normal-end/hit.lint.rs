pub fn list(rows: &[u32]) {
    for row in rows {
        println!("{row}"); //~ clippy::print_stdout
    }
}
