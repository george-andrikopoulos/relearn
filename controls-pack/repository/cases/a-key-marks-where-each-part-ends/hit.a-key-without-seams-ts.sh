# run: ast-grep scan -c "$PACK/ast-grep/sgconfig.yml" --filter '^a-key-without-seams-' . 2>/dev/null
# says: error[a-key-without-seams-ts]
cat > x.ts <<'EOF'
cache[`${user}${password}`] = 1;
EOF
commit x
