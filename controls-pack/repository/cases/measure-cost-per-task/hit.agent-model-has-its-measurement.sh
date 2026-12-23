# run: bash $GATES/added-line-patterns.sh
# says: agent-model-has-its-measurement [R:measure-cost-per-task]
mkdir agents; printf -- '---\nname: grep\nmodel: haiku\n---\n' > agents/grep.md; commit one
