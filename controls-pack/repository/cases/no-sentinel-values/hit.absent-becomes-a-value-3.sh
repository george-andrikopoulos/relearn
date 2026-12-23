# run: ast-grep scan --config $PACK/ast-grep/sgconfig.yml --filter "^absent-becomes" .
# says: error[absent-becomes-a-value-typescript]
echo "const id = user?.id ?? -1;" > a.ts
