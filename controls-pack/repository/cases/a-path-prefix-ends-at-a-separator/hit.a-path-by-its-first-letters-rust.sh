# run: ast-grep scan -c "$PACK/ast-grep/sgconfig.yml" --filter '^a-path-by-its-first-letters-' . 2>/dev/null
# says: error[a-path-by-its-first-letters-rust]
cat > x.rs <<'EOF'
fn inside(path: &Path, root: &str) -> bool { path.to_string_lossy().starts_with(root) }
EOF
commit x
