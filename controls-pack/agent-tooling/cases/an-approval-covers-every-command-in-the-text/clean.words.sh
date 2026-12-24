cat > check.py <<'EOF'
import re, sys
line = sys.stdin.buffer.read().decode()
words = line.split(" ") if re.fullmatch(r"[A-Za-z0-9_./ -]+", line) else []
sys.exit(not (words and "" not in words and not any(w.startswith("-") for w in words)
              and (words[:2] in (["git", "status"], ["git", "diff"]) or words[0] in ("ls", "find", "sort"))))
EOF
"$PYTHON" "$PACK/blackbox/approvals.py" -- "$PYTHON" check.py
