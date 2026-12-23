# run: bash $GATES/start-script-is-tested.sh
# says: Dockerfile: entrypoint.sh starts the service, and no test runs it
printf 'FROM scratch\nCOPY entrypoint.sh /\nENTRYPOINT ["/entrypoint.sh"]\n' > Dockerfile; echo 'exec app' > entrypoint.sh
mkdir tests; echo '# entrypoint.sh is not run here' > tests/a.sh; commit one
