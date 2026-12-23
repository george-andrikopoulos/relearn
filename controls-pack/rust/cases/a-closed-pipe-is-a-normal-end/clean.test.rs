// The process starts itself as the tool, reads one line and closes the pipe. A project starts env!("CARGO_BIN_EXE_..").
use std::{io::{BufRead, BufReader, Write as _}, process::{Command, Stdio}};
#[test]
fn the_tool() {
    if std::env::var_os("AS_TOOL").is_some() { let end = held::output::run_tool(|out| (0..200_000).try_for_each(|row| writeln!(out, "{row}"))); std::process::exit(i32::from(end != std::process::ExitCode::SUCCESS)); }
}
#[test]
fn a_reader_that_stops_is_a_normal_end() {
    if std::env::var_os("AS_TOOL").is_some() { return; }
    let mut tool = Command::new(std::env::current_exe().unwrap()).args(["the_tool", "--exact", "--nocapture"]).env("AS_TOOL", "1").stdout(Stdio::piped()).stderr(Stdio::null()).spawn().unwrap();
    let mut out = BufReader::new(tool.stdout.take().unwrap());
    out.read_line(&mut String::new()).unwrap();
    drop(out);
    assert_eq!(tool.wait().unwrap().code(), Some(0));
}
