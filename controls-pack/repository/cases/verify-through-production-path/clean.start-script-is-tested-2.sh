# run: bash $GATES/start-script-is-tested.sh
printf 'FROM scratch\nENTRYPOINT ["/entrypoint.sh"]\n' > Dockerfile; echo 'exec app' > entrypoint.sh
mkdir -p .github/workflows; echo '      - run: docker run --rm -e ALLOWED=x image' > .github/workflows/ci.yml; commit one
