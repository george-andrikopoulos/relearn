# run: ast-grep scan -c "$PACK/ast-grep/sgconfig.yml" --filter '^a-mapping-of-a-file-with-holes-' . 2>/dev/null
cat > x.c <<'EOF'
void *make(int fd, size_t len) {
  if (posix_fallocate(fd, 0, len) != 0) return 0;
  return mmap(0, len, PROT_READ | PROT_WRITE, MAP_SHARED, fd, 0);
}
EOF
commit x
