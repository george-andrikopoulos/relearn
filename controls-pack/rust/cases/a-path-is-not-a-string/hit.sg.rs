fn open(cmd: &mut Command, p: &Path) {
    cmd.arg(p.display().to_string()); //~ display-as-a-path
    cmd.arg(format!("{}", p.display())); //~ display-as-a-path
}
