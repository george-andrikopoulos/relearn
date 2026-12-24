# run: ast-grep scan -c "$PACK/ast-grep/sgconfig.yml" --filter '^a-count-that-may-be-zero-' . 2>/dev/null
# says: error[a-count-that-may-be-zero-rust]
cat > x.rs <<'EOF'
fn put(w: &mut impl Write, data: &[u8]) -> io::Result<()> {
    let mut off = 0;
    while off < data.len() {
        let n = w.write(&data[off..])?;
        off += n;
    }
    Ok(())
}
EOF
commit x
