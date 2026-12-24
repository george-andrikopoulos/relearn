# run: ast-grep scan -c "$PACK/ast-grep/sgconfig.yml" --filter '^one-block-too-many-' . 2>/dev/null
cat > x.ts <<'EOF'
const pages = Math.ceil(rows.length / pageSize);
EOF
commit x
