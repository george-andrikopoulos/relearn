# run: ast-grep scan -c "$PACK/ast-grep/sgconfig.yml" --filter '^a-path-by-its-first-letters-' . 2>/dev/null
cat > x.ts <<'EOF'
const ok = fullPath === rootDir || fullPath.startsWith(rootDir + path.sep);
EOF
commit x
