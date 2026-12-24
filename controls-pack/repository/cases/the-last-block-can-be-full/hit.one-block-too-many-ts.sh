# run: ast-grep scan -c "$PACK/ast-grep/sgconfig.yml" --filter '^one-block-too-many-' . 2>/dev/null
# says: error[one-block-too-many-ts]
cat > x.ts <<'EOF'
const pages = Math.floor(rows.length / pageSize) + 1;
EOF
commit x
