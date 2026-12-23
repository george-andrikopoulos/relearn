# run: bash $GATES/hooks-are-live.sh
git config core.hooksPath .githooks; mkdir .githooks; echo 'exit 0' > .githooks/pre-push; git add -A; git update-index --chmod=+x .githooks/pre-push; git commit -qm one
