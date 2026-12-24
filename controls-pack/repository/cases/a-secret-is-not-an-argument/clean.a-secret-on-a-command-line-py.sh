# run: ast-grep scan -c "$PACK/ast-grep/sgconfig.yml" --filter '^a-secret-on-a-command-line-' . 2>/dev/null
cat > x.py <<'EOF'
parser.add_argument("--password-file", help="a file with the password, or -")
EOF
commit x
