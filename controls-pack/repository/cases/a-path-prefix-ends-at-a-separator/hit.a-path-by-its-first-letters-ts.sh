# run: ast-grep scan -c "$PACK/ast-grep/sgconfig.yml" --filter '^a-path-by-its-first-letters-' . 2>/dev/null
# says: error[a-path-by-its-first-letters-ts]
cat > x.ts <<'EOF'
const ok = fullPath.startsWith(rootDir);
EOF
commit x
