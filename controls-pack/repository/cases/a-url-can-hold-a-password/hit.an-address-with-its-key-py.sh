# run: ast-grep scan -c "$PACK/ast-grep/sgconfig.yml" --filter '^an-address-with-its-key-' . 2>/dev/null
# says: error[an-address-with-its-key-py]
cat > x.py <<'EOF'
log.info(f"connecting to {database_url}")
EOF
commit x
