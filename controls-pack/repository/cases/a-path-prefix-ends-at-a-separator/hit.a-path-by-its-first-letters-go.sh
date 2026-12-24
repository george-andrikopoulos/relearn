# run: ast-grep scan -c "$PACK/ast-grep/sgconfig.yml" --filter '^a-path-by-its-first-letters-' . 2>/dev/null
# says: error[a-path-by-its-first-letters-go]
cat > x.go <<'EOF'
package p

func in(path, root string) bool { return strings.HasPrefix(path, root) }
EOF
commit x
