# run: ast-grep scan -c "$PACK/ast-grep/sgconfig.yml" --filter '^one-block-too-many-' . 2>/dev/null
# says: error[one-block-too-many-py]
cat > x.py <<'EOF'
pages = len(rows) // page_size + 1
EOF
commit x
