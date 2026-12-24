# run: ast-grep scan -c "$PACK/ast-grep/sgconfig.yml" --filter '^a-path-by-its-first-letters-' . 2>/dev/null
cat > x.rs <<'EOF'
fn inside(path: &Path, root: &Path) -> bool { path.starts_with(root) }
EOF
commit x
