# run: ast-grep scan -c "$PACK/ast-grep/sgconfig.yml" --filter '^one-block-too-many-' . 2>/dev/null
cat > x.go <<'EOF'
package p

func parts(totalSize, partSize int64) int64 { return (totalSize-1)/partSize + 1 }
EOF
commit x
