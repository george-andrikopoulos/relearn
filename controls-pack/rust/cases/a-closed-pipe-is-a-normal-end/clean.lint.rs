use std::process::ExitCode;
pub fn list(rows: &[u32]) -> ExitCode {
    held::output::run_tool(|out| rows.iter().try_for_each(|row| writeln!(out, "{row}")))
}
