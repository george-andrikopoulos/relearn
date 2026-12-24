# run: ast-grep scan -c "$PACK/ast-grep/sgconfig.yml" --filter '^a-path-by-its-first-letters-' . 2>/dev/null
# says: error[a-path-by-its-first-letters-py]
cat > x.py <<'EOF'
ok = str(path).startswith(str(root))
EOF
commit x
