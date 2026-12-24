# run: ast-grep scan -c "$PACK/ast-grep/sgconfig.yml" --filter '^a-path-by-its-first-letters-' . 2>/dev/null
cat > x.py <<'EOF'
ok = path.resolve().is_relative_to(root.resolve())
EOF
commit x
