# run: ast-grep scan -c "$PACK/ast-grep/sgconfig.yml" --filter '^a-key-without-seams-' . 2>/dev/null
# says: error[a-key-without-seams-go]
cat > x.go <<'EOF'
package p

func put(m map[string]int, user, pass string) { m[user+pass] = 1 }
EOF
commit x
