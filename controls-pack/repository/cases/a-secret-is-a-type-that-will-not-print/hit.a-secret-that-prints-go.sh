# run: ast-grep scan -c "$PACK/ast-grep/sgconfig.yml" --filter '^a-secret-that-prints-' . 2>/dev/null
# exit: 0
# says: warning[a-secret-that-prints-go]
cat > x.go <<'EOF'
package db

type Config struct {
	Host     string
	Password string
}
EOF
commit x
