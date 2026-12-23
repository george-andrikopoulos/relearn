# run: bash $GATES/charter-has-its-parts.sh
printf '# x\n\nSee `TODO.md`.\n\n```bash\nmake test\n```\n\n## Never break\n- a\n## Design decisions\n- One parser reads the rule files.\n  A second one drifts, so that the files mean two things.\n' > CLAUDE.md; commit one
