# run: ast-grep scan -c "$PACK/ast-grep/sgconfig.yml" --filter '^an-address-with-its-key-' . 2>/dev/null
cat > x.ts <<'EOF'
console.log(`connecting to ${shown(databaseUrl)}`);
EOF
commit x
