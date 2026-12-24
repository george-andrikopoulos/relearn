# run: ast-grep scan -c "$PACK/ast-grep/sgconfig.yml" --filter '^a-secret-on-a-command-line-' . 2>/dev/null
cat > x.sh <<'EOF'
printf 'header = "Authorization: Bearer %s"\n' "$TOKEN" | curl --config - https://api.example.com
some-tool --password-file="$PASSWORD_FILE"
EOF
commit x
