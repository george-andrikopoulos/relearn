# run: ast-grep scan --config $PACK/ast-grep/sgconfig.yml --filter '^parser-without-a-depth' .
echo 'fn parse_value(s: &mut Lexer, depth: u16) -> Result<Node, TooDeep> { parse_value(s, depth.checked_sub(1).ok_or(TooDeep)?) }' > a.rs
printf 'package p\n\nfunc parseValue(l *lexer, depth int) node {\n\treturn parseValue(l, depth-1)\n}\n\nfunc walk(n *node) {\n\twalk(n.left)\n}\n' > a.go
