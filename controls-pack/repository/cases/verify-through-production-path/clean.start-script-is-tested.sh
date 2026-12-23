# run: bash $GATES/start-script-is-tested.sh
printf 'FROM scratch\nENTRYPOINT ["/entrypoint.sh"]\n' > Dockerfile; echo 'exec app' > entrypoint.sh
mkdir -p tests .github/workflows; echo 'ALLOWED=x ./entrypoint.sh' > tests/start.sh; commit one
