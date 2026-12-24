# run: ast-grep scan -c "$PACK/ast-grep/sgconfig.yml" --filter '^a-secret-on-a-command-line-' . 2>/dev/null
cat > x.go <<'EOF'
package main

var passwordFile = flag.String("password-file", "", "a file with the password")
EOF
commit x
