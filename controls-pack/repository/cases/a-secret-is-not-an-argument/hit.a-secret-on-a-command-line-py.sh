# run: ast-grep scan -c "$PACK/ast-grep/sgconfig.yml" --filter '^a-secret-on-a-command-line-' . 2>/dev/null
# exit: 0
# says: warning[a-secret-on-a-command-line-py]
cat > x.py <<'EOF'
parser.add_argument("--password", help="the password")
EOF
commit x
