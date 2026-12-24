# run: ast-grep scan -c "$PACK/ast-grep/sgconfig.yml" --filter '^a-secret-that-prints-' . 2>/dev/null
cat > x.rs <<'EOF'
#[derive(Debug, Clone)]
pub struct Db {
    host: String,
    password: SecretString,
    password_file: String,
}
EOF
commit x
