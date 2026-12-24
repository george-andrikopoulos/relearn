# run: ast-grep scan -c "$PACK/ast-grep/sgconfig.yml" --filter '^a-rename-out-of-tmp-' . 2>/dev/null
# says: error[a-rename-out-of-tmp-ts]
cat > x.ts <<'EOF'
function save(target: string, text: string) {
  const tmp = join(tmpdir(), 'save');
  writeFileSync(tmp, text);
  renameSync(tmp, target);
}
EOF
commit x
