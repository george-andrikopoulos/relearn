# run: bash $GATES/glob-misses-a-subfolder.sh
# says: scripts/count-rules.sh:1: rules/*.md leaves out 1 tracked file(s)
mkdir -p rules/new scripts; echo : > rules/a.md; echo : > rules/new/b.md
echo "find rules -maxdepth 1 -name '*.md' | wc -l" > scripts/count-rules.sh; commit one
