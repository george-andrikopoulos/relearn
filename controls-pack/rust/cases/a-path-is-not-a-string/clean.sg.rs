fn open(cmd: &mut Command, p: &Path) {
    cmd.arg(p);
    eprintln!("opened {}", p.display());
}
