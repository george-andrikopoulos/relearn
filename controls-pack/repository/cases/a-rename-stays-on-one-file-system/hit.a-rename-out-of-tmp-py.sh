# run: ast-grep scan -c "$PACK/ast-grep/sgconfig.yml" --filter '^a-rename-out-of-tmp-' . 2>/dev/null
# says: error[a-rename-out-of-tmp-py]
cat > x.py <<'EOF'
def save(target, text):
    fd, tmp = tempfile.mkstemp()
    with open(fd, 'w') as f:
        f.write(text)
    os.replace(tmp, target)
EOF
commit x
