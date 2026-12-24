# run: ast-grep scan -c "$PACK/ast-grep/sgconfig.yml" --filter '^a-secret-that-prints-' . 2>/dev/null
cat > x.go <<'EOF'
package db

type Config struct {
	Host     string
	Password Secret
}
EOF
commit x
