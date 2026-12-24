# run: ast-grep scan -c "$PACK/ast-grep/sgconfig.yml" --filter '^an-address-with-its-key-' . 2>/dev/null
cat > x.py <<'EOF'
log.info(f"connecting to {shown(database_url)}")
EOF
commit x
