# run: ast-grep scan -c "$PACK/ast-grep/sgconfig.yml" --filter '^a-path-by-its-first-letters-' . 2>/dev/null
cat > x.go <<'EOF'
package p

func in(path, root string) bool { return Under(path, root) }
EOF
commit x
