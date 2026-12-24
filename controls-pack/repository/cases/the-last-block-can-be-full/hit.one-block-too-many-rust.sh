# run: ast-grep scan -c "$PACK/ast-grep/sgconfig.yml" --filter '^one-block-too-many-' . 2>/dev/null
# says: error[one-block-too-many-rust]
cat > x.rs <<'EOF'
fn blocks(data: &[u8], size: usize) -> usize { data.len() / size + 1 }
EOF
commit x
