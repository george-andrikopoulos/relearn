# run: ast-grep scan -c "$PACK/ast-grep/sgconfig.yml" --filter '^a-rename-out-of-tmp-' . 2>/dev/null
cat > x.rs <<'EOF'
fn save(target: &Path, b: &[u8]) -> io::Result<()> {
    let mut f = NamedTempFile::new_in(target.parent().unwrap_or(target))?;
    f.write_all(b)?;
    f.persist(target)?;
    Ok(())
}
EOF
commit x
