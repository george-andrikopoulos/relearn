# run: ast-grep scan --config $PACK/ast-grep/sgconfig.yml --filter "^absent-becomes" .
echo "fn age(s: State) -> Liveness { match s { State::Stopped => Liveness::Stopped, State::Running(a) => Liveness::Running(a) } }" > a.rs
echo "age = found if found is not None else None" > a.py; echo "const id = user?.id ?? null; const i = s.indexOf('a');" > a.ts
echo "class A { int a(Optional<Integer> o) { return o.orElseThrow(); } }" > A.java
printf 'package p\n\nfunc a() (int, error) {\n\tif errors.Is(err, sql.ErrNoRows) {\n\t\treturn 0, ErrNotFound\n\t}\n\treturn 1, nil\n}\n' > a.go
