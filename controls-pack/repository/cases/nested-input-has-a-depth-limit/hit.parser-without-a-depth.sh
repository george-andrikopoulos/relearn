# run: ast-grep scan --config $PACK/ast-grep/sgconfig.yml --filter '^parser-without-a-depth' .
# says: error[parser-without-a-depth-rust]
echo 'fn parse_value(s: &mut Lexer) -> Node { if s.eat("[") { return parse_value(s); } Node::Leaf }' > a.rs
