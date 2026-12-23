# run: ast-grep scan --config $PACK/ast-grep/sgconfig.yml --filter '^parser-without-a-depth' .
# says: error[parser-without-a-depth-go]
printf 'package p\n\nfunc parseValue(l *lexer) node {\n\tif l.eat() {\n\t\treturn parseValue(l)\n\t}\n\treturn leaf\n}\n' > a.go
