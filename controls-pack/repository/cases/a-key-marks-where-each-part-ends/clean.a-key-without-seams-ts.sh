# run: ast-grep scan -c "$PACK/ast-grep/sgconfig.yml" --filter '^a-key-without-seams-' . 2>/dev/null
cat > x.ts <<'EOF'
cache.set(JSON.stringify([user, password]), 1);
EOF
commit x
