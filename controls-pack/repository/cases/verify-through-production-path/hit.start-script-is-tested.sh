# run: bash $GATES/start-script-is-tested.sh
# says: config.yaml: run.sh starts the service, and no test runs it
# The incident of 2026-07-16: the smoke test started the server itself, with a developer override.
printf 'name: x\nslug: x\n' > config.yaml; echo 'export ALLOWED_CIDRS="$(bashio::config allow)"; exec node server.js' > run.sh
echo 'spawn("node", ["server.js"], {env: {OPTIONS_FILE: "dev.json"}})' > smoke-list.mjs; commit one
