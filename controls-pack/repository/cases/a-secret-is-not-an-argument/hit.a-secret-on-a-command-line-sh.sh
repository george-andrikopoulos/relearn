# run: ast-grep scan -c "$PACK/ast-grep/sgconfig.yml" --filter '^a-secret-on-a-command-line-' . 2>/dev/null
# exit: 0
# says: warning[a-secret-on-a-command-line-sh]
cat > x.sh <<'EOF'
curl -H "Authorization: Bearer $TOKEN" https://api.example.com
EOF
commit x
