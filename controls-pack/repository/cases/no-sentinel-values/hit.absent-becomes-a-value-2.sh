# run: ast-grep scan --config $PACK/ast-grep/sgconfig.yml --filter "^absent-becomes" .
# says: error[absent-becomes-a-value-python]
echo "age = found if found is not None else -1" > a.py
