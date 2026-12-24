# run: ast-grep scan -c "$PACK/ast-grep/sgconfig.yml" --filter '^a-rename-out-of-tmp-' . 2>/dev/null
cat > x.go <<'EOF'
package p

func save(target string, b []byte) error {
	f, err := os.CreateTemp(filepath.Dir(target), "save")
	if err != nil {
		return err
	}
	f.Write(b)
	return os.Rename(f.Name(), target)
}
EOF
commit x
