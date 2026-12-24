# run: ast-grep scan -c "$PACK/ast-grep/sgconfig.yml" --filter '^a-secret-that-prints-' . 2>/dev/null
cat > x.py <<'EOF'
@dataclass
class Db:
    host: str
    password: Secret
    token_count: int
EOF
commit x
