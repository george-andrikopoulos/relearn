# run: ast-grep scan -c "$PACK/ast-grep/sgconfig.yml" --filter '^an-address-with-its-key-' . 2>/dev/null
# says: error[an-address-with-its-key-go]
cat > x.go <<'EOF'
package db

func open(dsn string) error {
	return fmt.Errorf("cannot reach %s", dsn)
}
EOF
commit x
