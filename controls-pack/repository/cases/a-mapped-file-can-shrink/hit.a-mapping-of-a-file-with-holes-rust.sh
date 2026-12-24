# run: ast-grep scan -c "$PACK/ast-grep/sgconfig.yml" --filter '^a-mapping-of-a-file-with-holes-' . 2>/dev/null
# says: error[a-mapping-of-a-file-with-holes-rust]
cat > x.rs <<'EOF'
fn make(file: &File, len: u64) -> io::Result<MmapMut> {
    file.set_len(len)?;
    unsafe { MmapMut::map_mut(file) }
}
EOF
commit x
