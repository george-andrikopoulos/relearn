# run: ast-grep scan --config $PACK/ast-grep/sgconfig.yml --filter "^absent-becomes" .
# says: error[absent-becomes-a-value-go]
printf 'package p\n\nfunc a() (int, error) {\n\tif errors.Is(err, sql.ErrNoRows) {\n\t\treturn 0, nil\n\t}\n\treturn 1, nil\n}\n' > a.go
