# run: ast-grep scan -c "$PACK/ast-grep/sgconfig.yml" --filter '^a-mapping-of-a-file-with-holes-' . 2>/dev/null
cat > x.rs <<'EOF'
fn make(file: &File, len: u64) -> io::Result<MmapMut> {
    rustix::fs::fallocate(file, FallocateFlags::empty(), 0, len)?;
    // SAFETY: only this process has the file, and it never shortens it
    unsafe { MmapMut::map_mut(file) }
}
EOF
commit x
