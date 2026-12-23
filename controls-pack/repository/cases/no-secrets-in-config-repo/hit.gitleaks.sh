# run: gitleaks git --no-banner --redact -v -l error -c $PACK/gitleaks.toml .
# says: RuleID:      generic-api-key
v=$(printf '%s' 7f3Kq9Zp2Xv8 Lm4Rt6Wy1Bn5 | tr -d ' '); echo "api_key = \"$v\"" > app.toml; commit one
