# run: ast-grep scan -c "$PACK/ast-grep/sgconfig.yml" --filter '^a-key-without-seams-' . 2>/dev/null
# says: error[a-key-without-seams-py]
cat > x.py <<'EOF'
cache[f"{user}{password}"] = 1
EOF
commit x
