# run: ast-grep scan -c "$PACK/ast-grep/sgconfig.yml" --filter '^a-mapping-of-a-file-with-holes-' . 2>/dev/null
cat > x.go <<'EOF'
package p

func create(f *os.File, n int) ([]byte, error) {
	if err := unix.Fallocate(int(f.Fd()), 0, 0, int64(n)); err != nil {
		return nil, err
	}
	return unix.Mmap(int(f.Fd()), 0, n, unix.PROT_WRITE, unix.MAP_SHARED)
}
EOF
commit x
