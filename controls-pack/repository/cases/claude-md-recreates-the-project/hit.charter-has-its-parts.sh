# run: bash $GATES/charter-has-its-parts.sh
# says: CLAUDE.md:12: a decision with no reason: - One parser reads the rule files.
printf '# x\n\nSee `TODO.md`.\n\n```bash\nmake test\n```\n\n## Never break\n- a\n## Design decisions\n- One parser reads the rule files.\n' > CLAUDE.md; commit one
