# run: ast-grep scan -c "$PACK/ast-grep/sgconfig.yml" --filter '^a-count-that-may-be-zero-' . 2>/dev/null
cat > x.rs <<'EOF'
fn put(w: &mut impl Write, data: &[u8]) -> io::Result<()> {
    let mut off = 0;
    while off < data.len() {
        match w.write(&data[off..])? {
            0 => return Err(io::ErrorKind::WriteZero.into()),
            n => off += n,
        }
    }
    Ok(())
}
EOF
commit x
