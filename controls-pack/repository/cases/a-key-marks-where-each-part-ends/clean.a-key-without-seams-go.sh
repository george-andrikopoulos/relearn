# run: ast-grep scan -c "$PACK/ast-grep/sgconfig.yml" --filter '^a-key-without-seams-' . 2>/dev/null
cat > x.go <<'EOF'
package p

type key struct{ user, pass string }

func put(m map[key]int, user, pass string) { m[key{user, pass}] = 1 }
EOF
commit x
