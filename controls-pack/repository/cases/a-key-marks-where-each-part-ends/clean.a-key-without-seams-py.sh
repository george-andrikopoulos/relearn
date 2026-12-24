# run: ast-grep scan -c "$PACK/ast-grep/sgconfig.yml" --filter '^a-key-without-seams-' . 2>/dev/null
cat > x.py <<'EOF'
cache[user, password] = 1
EOF
commit x
