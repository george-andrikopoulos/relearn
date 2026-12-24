# run: ast-grep scan -c "$PACK/ast-grep/sgconfig.yml" --filter '^one-block-too-many-' . 2>/dev/null
cat > x.rs <<'EOF'
fn blocks(data: &[u8], size: usize) -> usize { data.len().div_ceil(size) }
EOF
commit x
