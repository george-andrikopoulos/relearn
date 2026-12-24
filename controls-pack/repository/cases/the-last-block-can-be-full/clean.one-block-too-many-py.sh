# run: ast-grep scan -c "$PACK/ast-grep/sgconfig.yml" --filter '^one-block-too-many-' . 2>/dev/null
cat > x.py <<'EOF'
pages = -(-len(rows) // page_size)
EOF
commit x
