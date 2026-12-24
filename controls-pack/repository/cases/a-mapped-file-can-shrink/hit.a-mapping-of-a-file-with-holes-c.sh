# run: ast-grep scan -c "$PACK/ast-grep/sgconfig.yml" --filter '^a-mapping-of-a-file-with-holes-' . 2>/dev/null
# says: error[a-mapping-of-a-file-with-holes-c]
cat > x.c <<'EOF'
void *make(int fd, size_t len) {
  if (ftruncate(fd, len) != 0) return 0;
  return mmap(0, len, PROT_READ | PROT_WRITE, MAP_SHARED, fd, 0);
}
EOF
commit x
