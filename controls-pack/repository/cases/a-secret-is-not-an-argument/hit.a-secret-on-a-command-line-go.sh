# run: ast-grep scan -c "$PACK/ast-grep/sgconfig.yml" --filter '^a-secret-on-a-command-line-' . 2>/dev/null
# exit: 0
# says: warning[a-secret-on-a-command-line-go]
cat > x.go <<'EOF'
package main

var password = flag.String("password", "", "the password")
EOF
commit x
