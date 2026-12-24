# run: ast-grep scan -c "$PACK/ast-grep/sgconfig.yml" --filter '^an-address-with-its-key-' . 2>/dev/null
# says: error[an-address-with-its-key-ts]
cat > x.ts <<'EOF'
console.log(`connecting to ${databaseUrl}`);
EOF
commit x
