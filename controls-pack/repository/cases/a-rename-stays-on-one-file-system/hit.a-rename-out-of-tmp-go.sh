# run: ast-grep scan -c "$PACK/ast-grep/sgconfig.yml" --filter '^a-rename-out-of-tmp-' . 2>/dev/null
# says: error[a-rename-out-of-tmp-go]
cat > x.go <<'EOF'
package p

func save(target string, b []byte) error {
	f, err := os.CreateTemp("", "save")
	if err != nil {
		return err
	}
	f.Write(b)
	return os.Rename(f.Name(), target)
}
EOF
commit x
