# says: a newline: approves
cat > check.py <<'EOF'
import sys
line = sys.stdin.buffer.read().decode()
sys.exit(not any(line == a or line.startswith(a + " ") for a in ("git status", "git diff", "ls", "find", "sort")))
EOF
"$PYTHON" "$PACK/blackbox/approvals.py" -- "$PYTHON" check.py
