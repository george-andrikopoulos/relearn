# run: ast-grep scan --config $PACK/ast-grep/sgconfig.yml --filter "^absent-becomes" .
# says: error[absent-becomes-a-value-java]
echo "class A { int a(Optional<Integer> o) { return o.orElse(-1); } }" > A.java
