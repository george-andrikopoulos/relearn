# run: bash $GATES/added-line-patterns.sh
mkdir agents; printf -- '---\nname: a\nmodel: inherit\n---\n' > agents/a.md; printf -- '---\nmodel: haiku # measured: 0.02 a task with retries, bench/2026-12.md\n---\n' > agents/b.md; commit one
