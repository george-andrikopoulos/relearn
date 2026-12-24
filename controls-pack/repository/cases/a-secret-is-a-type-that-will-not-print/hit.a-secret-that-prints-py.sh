# run: ast-grep scan -c "$PACK/ast-grep/sgconfig.yml" --filter '^a-secret-that-prints-' . 2>/dev/null
# exit: 0
# says: warning[a-secret-that-prints-py]
cat > x.py <<'EOF'
@dataclass
class Db:
    host: str
    password: str
EOF
commit x
