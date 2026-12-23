# run: gitleaks git --no-banner --redact -v -l error -c $PACK/gitleaks.toml .
echo 'api_key = "${API_KEY}"' > app.toml; commit one
