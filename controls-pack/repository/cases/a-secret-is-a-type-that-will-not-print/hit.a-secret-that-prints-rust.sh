# run: ast-grep scan -c "$PACK/ast-grep/sgconfig.yml" --filter '^a-secret-that-prints-' . 2>/dev/null
# exit: 0
# says: warning[a-secret-that-prints-rust]
cat > x.rs <<'EOF'
#[derive(Debug, Clone)]
pub struct Db {
    host: String,
    password: String,
}
EOF
commit x
