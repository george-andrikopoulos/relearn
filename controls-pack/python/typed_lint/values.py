"""Checks on values: presence, strings, iterators, copies, closed sets of states, records, defaults, caches."""

from __future__ import annotations

import ast
from collections.abc import Iterator

from mypy.argmap import map_actuals_to_formals
from mypy.nodes import ArgKind, TypeInfo
from mypy.types import AnyType, CallableType, Instance, LiteralType, NoneType, Overloaded, ProperType, TupleType, TypedDictType, TypeVarType, get_proper_type

from .model import FUNCTIONS, File, argument, defines, exactly, is_a, members, optional, span, unknown

MUTABLE = (
    "builtins.list", "builtins.dict", "builtins.set", "builtins.bytearray",
    "collections.deque", "collections.defaultdict", "collections.OrderedDict", "collections.Counter",
)  # fmt: skip
MUTATORS = frozenset(
    "append extend insert remove pop clear sort reverse add discard update setdefault popitem appendleft popleft "
    "difference_update intersection_update symmetric_difference_update".split()
)
PASSES = "Iterable Iterator Sequence Collection Container Set AbstractSet Reversible Generator".split()


# --- R:truthiness-is-not-presence
def truth_tests(file: File) -> Iterator[ast.expr]:
    """Each expression that is tested for truth."""

    def inside(test: ast.expr) -> Iterator[ast.expr]:
        match test:
            case ast.UnaryOp(op=ast.Not()):
                yield from inside(test.operand)
            case ast.BoolOp():
                for v in test.values:
                    yield from inside(v)
            case _:
                yield test

    for n in ast.walk(file.tree):
        match n:
            case ast.If() | ast.While() | ast.IfExp() | ast.Assert():
                yield from inside(n.test)
            case ast.comprehension():
                for c in n.ifs:
                    yield from inside(c)
            case ast.BoolOp():
                for v in n.values[:-1]:
                    yield from inside(v)
            case ast.UnaryOp(op=ast.Not()):
                yield from inside(n.operand)
            case ast.match_case(guard=ast.expr() as g):
                yield from inside(g)
            case ast.Call(func=ast.Name(id="bool"), args=[only]):
                yield from inside(only)
            case _:
                pass


def can_be_falsy(t: ProperType) -> bool:
    match t:
        case NoneType():
            return False
        case LiteralType():
            return not t.value
        case TupleType():
            return not t.items
        case AnyType() | TypeVarType() | TypedDictType():
            return True
        case Instance():
            return defines(t, "__bool__") or defines(t, "__len__") or exactly(t, "builtins.object") or t.type.is_protocol
        case _:
            return False


VALUES = ("builtins.int", "builtins.str", "builtins.float", "builtins.bytes", "builtins.tuple", "builtins.complex")
SINGLETONS = ("enum.Enum", "builtins.bool")


def is_value(t: ProperType | None) -> bool:
    kinds = [m for m in members(t) if not isinstance(m, NoneType)]
    return bool(kinds) and all(is_a(m, *VALUES) and not is_a(m, *SINGLETONS) for m in kinds)


def items_tested(file: File) -> None:
    """filter(None, xs), any(xs) and all(xs) test each item for truth."""
    for c in file.walk(ast.Call):
        assert isinstance(c, ast.Call)
        named = file.callees(c)
        if "builtins.filter" in named and len(c.args) == 2 and is_none(c.args[0]):
            over = c.args[1]
        elif named & {"builtins.any", "builtins.all"} and len(c.args) == 1 and not isinstance(c.args[0], ast.GeneratorExp):
            over = c.args[0]
        else:
            continue
        t = file.type_of(over)
        args = t.args if isinstance(t, Instance) else t.items if isinstance(t, TupleType) else ()
        if any(optional(i) and any(can_be_falsy(m) for m in members(i)) for a in args if (i := get_proper_type(a))):
            file.report(c, "truth-of-optional", f"`{ast.unparse(c)}` drops 0 and the empty with the None")


def presence(file: File) -> None:
    items_tested(file)
    for test in truth_tests(file):
        t = file.type_of(test)
        falsy = [m for m in members(t) if can_be_falsy(m)]
        if optional(t) and falsy:
            check = "truth-of-optional-bool" if all(is_a(m, "builtins.bool") for m in falsy) else "truth-of-optional"
            file.report(test, check, f"`{ast.unparse(test)}` is {t}: write `is None`, a falsy value is a value")
        elif unknown(t) and isinstance(test, (ast.Name, ast.Attribute, ast.Subscript, ast.Call)):
            file.report(test, "truth-of-unknown", f"`{ast.unparse(test)}` has no known type: absent, or zero?")
    for n in file.walk(ast.Compare):
        assert isinstance(n, ast.Compare)
        sides = [n.left, *n.comparators]
        for op, a, b in zip(n.ops, sides, sides[1:], strict=False):
            if not isinstance(op, (ast.Is, ast.IsNot)):
                continue
            if any(isinstance(s, ast.Constant) and (s.value is None or isinstance(s.value, bool)) for s in (a, b)):
                continue
            if any(is_value(file.type_of(s)) for s in (a, b)):
                file.report(n, "is-on-value", f"`{ast.unparse(n)}` compares identity: use ==")


# --- R:a-string-is-a-list-of-letters
def is_text(t: ProperType | None) -> bool:
    return any(is_a(m, "builtins.str") for m in members(t))


def takes_strings(formal: ProperType) -> bool:
    """An iterable of str that does not also name str itself."""
    parts = members(formal)
    if any(exactly(m, "builtins.str") for m in parts):
        return False
    return any(
        isinstance(m, Instance)
        and m.type.fullname.rpartition(".")[2] in PASSES
        and len(m.args) >= 1
        and exactly(get_proper_type(m.args[0]), "builtins.str")
        for m in parts
    )


def strings(file: File) -> None:
    for n in ast.walk(file.tree):
        match n:
            case ast.arg(annotation=ast.expr() as note) | ast.AnnAssign(annotation=note):
                if base := accepts_bare_string(note):
                    message = f"{base}[str] accepts one bare string: list[str] | tuple[str, ...] or SequenceNotStr"
                    file.report(n, "bare-string-fits", message)
            case ast.Call():
                string_argument(file, n)
            case ast.For(iter=over) | ast.comprehension(iter=over):
                kinds = members(file.type_of(over))
                if is_text(file.type_of(over)) and any(is_a(k, "typing.Iterable") and not is_text(k) for k in kinds):
                    file.report(over, "string-or-list-iterated", f"`{ast.unparse(over)}` may be one string here")
            case _:
                pass


def one_string_for_many(file: File) -> None:
    """`x: Sequence[str] = "sql"`, and `x = (".txt")`, which is the string and no tuple."""
    for n in file.walk(ast.Assign, ast.AnnAssign, ast.Compare):
        match n:
            case ast.AnnAssign(annotation=note, value=ast.Constant(value=str()) as v) if accepts_bare_string(note):
                file.report(n, "string-for-a-list", f"{v.value!r} is read letter by letter here: ({v.value!r},)")
            case ast.Assign(value=ast.Constant(value=str()) as v) | ast.AnnAssign(value=ast.Constant(value=str()) as v):
                if in_parentheses(file, v):
                    file.report(n, "string-for-a-list", f"({v.value!r}) is a string and no tuple: ({v.value!r},)")
            case ast.Compare(ops=[ast.In() | ast.NotIn()], comparators=[ast.Constant(value=str()) as v]):
                if in_parentheses(file, v):
                    file.report(n, "string-for-a-list", f"in ({v.value!r}) looks for a part of the string: ({v.value!r},)")
            case _:
                pass


def in_parentheses(file: File, v: ast.Constant) -> bool:
    if v.end_lineno != v.lineno or v.end_col_offset is None:
        return False
    line = file.lines[v.lineno - 1].encode()
    return line[: v.col_offset].rstrip().endswith(b"(") and line[v.end_col_offset :].lstrip().startswith(b")")


def accepts_bare_string(note: ast.AST) -> str | None:
    """The name of an `Iterable[str]` in `note`. `str | Iterable[str]` says that one string is expected, and passes."""
    match note:
        case ast.BinOp():
            if "str" in [ast.unparse(m) for m in ast.walk(note) if isinstance(m, ast.Name) and m in union(note)]:
                return None
        case ast.Subscript(value=ast.Name(id=base) | ast.Attribute(attr=base), slice=ast.Name(id="str")):
            return base if base in PASSES[:5] else None
        case _:
            pass
    return next((found for c in ast.iter_child_nodes(note) if (found := accepts_bare_string(c))), None)


def union(note: ast.expr) -> list[ast.expr]:
    return [*union(note.left), *union(note.right)] if isinstance(note, ast.BinOp) else [note]


SPLITS = {"builtins.list", "builtins.set", "builtins.tuple", "builtins.frozenset"}


def actual_and_formal(call: ast.Call, callee: CallableType) -> Iterator[tuple[ast.expr, ProperType]]:
    """Each argument with the parameter type it meets. Nothing for a call that uses * or **."""
    if any(isinstance(a, ast.Starred) for a in call.args) or any(k.arg is None for k in call.keywords):
        return
    actuals = [*call.args, *(k.value for k in call.keywords)]
    kinds = [ArgKind.ARG_POS] * len(call.args) + [ArgKind.ARG_NAMED] * len(call.keywords)
    names = [None] * len(call.args) + [k.arg for k in call.keywords]
    formals = map_actuals_to_formals(kinds, names, callee.arg_kinds, callee.arg_names, lambda i: callee.arg_types[i])
    for formal, given in enumerate(formals):
        for i in given:
            yield actuals[i], get_proper_type(callee.arg_types[formal])


def string_argument(file: File, call: ast.Call) -> None:
    if file.callees(call) & SPLITS and call.args:
        t = file.type_of(call.args[0])
        if is_text(t) and len(members(t)) > 1:
            file.report(call, "letters-of-a-string", f"`{ast.unparse(call)}` splits a bare string into letters")
        return
    callee = file.type_of(call.func)
    # enumerate, zip and iter take any iterable: there mypy filled in `str` from the argument itself.
    generic = any(t.startswith(("builtins.", "itertools.")) and t.count(".") == 1 for t in file.callees(call))
    if generic or not isinstance(callee, CallableType):
        return
    for actual, formal in actual_and_formal(call, callee):
        if takes_strings(formal) and is_text(file.type_of(actual)):
            file.report(call, "string-passed-as-list", f"`{ast.unparse(actual)}` is a str, read here letter by letter")


# --- R:a-type-hint-is-checked-or-it-is-a-comment
def trusted_any(file: File) -> None:
    """An Any that meets a type is believed. `raw: object = json.loads(text)` makes the checker ask for a parse."""
    for n in ast.walk(file.tree):
        match n:
            case ast.AnnAssign(annotation=ast.Name(id="object")):
                continue
            case ast.Assign(value=v) | ast.AnnAssign(value=ast.expr() as v) | ast.Return(value=ast.expr() as v):
                given = [v]
            case ast.Attribute(value=v, ctx=ast.Load()) if not file.names.get(span(n)):
                given = [v]
            case ast.BinOp():
                given = [n.left, n.right]
            case ast.Compare() if not isinstance(n.ops[0], (ast.Is, ast.IsNot)):
                given = [n.left, *n.comparators]
            case ast.Call() if isinstance(file.type_of(n.func), Overloaded) and not file.type_of(n.func).is_type_obj():  # type: ignore[union-attr]
                given = list(n.args)
            case ast.Call() if isinstance(callee := file.type_of(n.func), CallableType):
                given = [a for a, formal in actual_and_formal(n, callee) if not unknown(formal) and not exactly(formal, "builtins.object")]
                if callee.is_type_obj() or file.callees(n) & {"builtins.isinstance"}:
                    continue
            case _:
                continue
        for v in given:
            special = isinstance(v, ast.Call) and any(t.startswith("typing.") for t in file.callees(v))
            if isinstance(file.type_of(v), AnyType) and not special:
                file.report(v, "any-trusted", f"`{ast.unparse(v)[:60]}` is Any here: bind it to `object` and parse it")


# --- R:an-iterator-is-consumed-once
ONE_PASS = ("typing.Iterable", "typing.AsyncIterable")
READS_ALL = frozenset(
    "builtins.list builtins.tuple builtins.set builtins.frozenset builtins.dict builtins.sum builtins.any "
    "builtins.all builtins.min builtins.max builtins.sorted".split()
)


def is_one_pass(t: ProperType | None) -> bool:
    return defines(t, "__next__") or defines(t, "__anext__") or exactly(t, *ONE_PASS)


def iterators(file: File) -> None:
    for scope in file.walk(ast.FunctionDef, ast.AsyncFunctionDef, ast.Module):
        reads = dict[str, list[ast.Name]]()
        for n in ast.walk(scope):
            if isinstance(n, ast.Name) and isinstance(n.ctx, ast.Load) and consumes(file, n):
                if (file.function_of(n) or file.tree) is scope and is_one_pass(file.type_of(n)):
                    reads.setdefault(n.id, []).append(n)
        for name, uses in reads.items():
            uses.sort(key=lambda u: (u.lineno, u.col_offset))
            again = next((b for i, b in enumerate(uses) for a in uses[:i] if follows(file, scope, name, a, b)), None)
            again = again or next((u for u in uses if loops_over(file, scope, name, u)), None)
            if again is not None:
                file.report(again, "iterator-read-twice", f"`{name}` is one pass long, and was already read")


def consumes(file: File, name: ast.Name) -> bool:
    parent = file.parents[name]
    match parent:
        case ast.For(iter=it) | ast.AsyncFor(iter=it) | ast.comprehension(iter=it):
            return it is name
        case ast.Starred() | ast.YieldFrom():
            return True
        case ast.Call():
            return name in parent.args and bool(file.callees(parent) & READS_ALL)
        case _:
            return False


def branches(file: File, node: ast.AST) -> dict[int, str]:
    """For each `if`, `try` or `match` around `node`, which arm it is in."""
    arms = dict[int, str]()
    below = node
    for a in file.ancestors(node):
        for name, value in ast.iter_fields(a):
            if isinstance(value, list) and below in value:
                if isinstance(a, ast.If) and name in ("body", "orelse"):
                    arms[id(a)] = name
                elif isinstance(a, ast.Match) or (isinstance(a, ast.Try) and name == "handlers"):
                    arms[id(a)] = f"{name}{value.index(below)}"
                elif isinstance(a, ast.Try) and name == "orelse":
                    arms[id(a)] = name
        below = a
    return arms


def leaves(file: File, node: ast.AST, scope: ast.AST) -> ast.AST | None:
    """The innermost branch around `node` that ends in return, raise, continue or break."""
    below = node
    for a in file.ancestors(node):
        if a is scope:
            return None
        if isinstance(a, ast.Return):
            return a
        for _, value in ast.iter_fields(a):
            if isinstance(value, list) and below in value and isinstance(a, (ast.If, ast.match_case, ast.ExceptHandler)):
                if isinstance(value[-1], (ast.Return, ast.Raise, ast.Continue, ast.Break)):
                    return a
        below = a
    return None


def rebinds(scope: ast.AST, name: str) -> list[ast.Name]:
    return [n for n in ast.walk(scope) if isinstance(n, ast.Name) and n.id == name and isinstance(n.ctx, ast.Store)]


def follows(file: File, scope: ast.AST, name: str, a: ast.Name, b: ast.Name) -> bool:
    first, second = branches(file, a), branches(file, b)
    if any(second.get(k, arm) != arm for k, arm in first.items()):
        return False
    gone = leaves(file, a, scope)
    if gone is not None and gone not in set(file.ancestors(b)):
        return False
    # An assignment statement binds after its right-hand side was read.
    where_a, where_b = span(a)[:2], span(b)[:2]
    return not any(where_a < span(s)[:2] < where_b or s.lineno == a.lineno for s in rebinds(scope, name))


def loops_over(file: File, scope: ast.AST, name: str, use: ast.Name) -> bool:
    """Read in full inside a loop, and bound outside it."""
    below: ast.AST = use
    for a in file.ancestors(use):
        if a is scope:
            return False
        looping = isinstance(a, (ast.For, ast.AsyncFor, ast.While)) and below in a.body
        if looping and isinstance(a, (ast.For, ast.AsyncFor, ast.While)):
            inside = any(a.lineno <= s.lineno <= (a.end_lineno or 0) for s in rebinds(a, name))
            stops = isinstance(a.body[-1], (ast.Return, ast.Raise, ast.Break))
            return not inside and not stops and leaves(file, use, a) is None
        below = a
    return False


# --- R:a-copy-is-one-level-deep
def is_container(t: ProperType | None) -> bool:
    return any(exactly(m, *MUTABLE) for m in members(t))


def holds_containers(t: ProperType | None) -> bool:
    return isinstance(t, Instance) and any(is_container(get_proper_type(a)) for a in t.args)


def copies(file: File) -> None:
    for n in ast.walk(file.tree):
        match n:
            case ast.BinOp(op=ast.Mult(), left=(ast.List(elts=items) | ast.Tuple(elts=items))) if any(
                is_container(file.type_of(i)) and not isinstance(i, (ast.Name, ast.Attribute)) for i in items
            ):
                file.report(n, "repeated-mutable", f"`{ast.unparse(n)}` holds one object many times")
            case ast.Call(func=ast.Attribute(attr="copy", value=of), args=[]) if holds_containers(file.type_of(of)):
                file.report(n, "shallow-copy-of-nested", f"`{ast.unparse(n)}` shares the inner containers")
            case ast.Call(args=[of]) if "copy.copy" in file.callees(n) and holds_containers(file.type_of(of)):
                file.report(n, "shallow-copy-of-nested", f"`{ast.unparse(n)}` shares the inner containers")
            case ast.FunctionDef() | ast.AsyncFunctionDef():
                mutated_arguments(file, n)
            case _:
                pass


def mutated_arguments(file: File, function: ast.FunctionDef | ast.AsyncFunctionDef) -> None:
    """A function that both changes its argument and returns a value looks like one that does not change it."""
    if not any(
        isinstance(r, ast.Return) and r.value is not None and not is_none(r.value) and file.function_of(r) is function
        for r in ast.walk(function)
    ):
        return
    names = {a.arg for a in (*function.args.posonlyargs, *function.args.args, *function.args.kwonlyargs)}
    names -= {"self", "cls"}
    names -= {n.id for n in ast.walk(function) if isinstance(n, ast.Name) and isinstance(n.ctx, ast.Store)}
    for n in ast.walk(function):
        match n:
            case ast.Call(func=ast.Attribute(value=ast.Name(id=name) as target, attr=verb)) if verb in MUTATORS:
                pass
            case ast.Subscript(value=ast.Name(id=name) as target, ctx=(ast.Store() | ast.Del())):
                pass
            case _:
                continue
        if name in names and is_container(file.type_of(target)):
            file.report(n, "mutates-argument", f"`{function.name}` returns a value and also changes its argument `{name}`")


def is_none(e: ast.expr) -> bool:
    return isinstance(e, ast.Constant) and e.value is None


# --- R:a-match-ends-in-assert-never
def is_enum(t: ProperType) -> bool:
    return is_a(t, "enum.Enum")


def is_state(t: ProperType) -> bool:
    return is_enum(t) or (isinstance(t, LiteralType) and not isinstance(t.value, bool))


def is_closed(t: ProperType | None) -> bool:
    """An Enum, a Literal, or a union of classes. None may be one of the members."""
    kinds = [k for k in members(t) if not isinstance(k, NoneType)]
    if not kinds or any(unknown(k) for k in kinds):
        return False
    return all(is_state(k) for k in kinds) or (len(kinds) > 1 and all(isinstance(k, Instance) for k in kinds))


def ends_in_assert_never(body: list[ast.stmt]) -> bool:
    return any(
        isinstance(c, ast.Call) and ast.unparse(c.func).rpartition(".")[2] == "assert_never"
        for s in body
        for c in ast.walk(s)
    )


def subject_of(test: ast.expr) -> tuple[ast.expr, list[ast.expr]] | None:
    match test:
        case ast.Compare(left=left, ops=[ast.Eq() | ast.Is()], comparators=[right]):
            return left, [right]
        case ast.Compare(
            left=left, ops=[ast.In()], comparators=[ast.Tuple(elts=e) | ast.List(elts=e) | ast.Set(elts=e)]
        ):
            return left, e
        case _:
            return None


def states(file: File) -> None:
    for n in ast.walk(file.tree):
        match n:
            case ast.Match():
                t = file.type_of(n.subject)
                last = n.cases[-1]
                wild = isinstance(last.pattern, ast.MatchAs) and last.pattern.pattern is None and last.guard is None
                if wild and not ends_in_assert_never(last.body):
                    if is_closed(t):
                        file.report(last.pattern, "forgotten-case", f"`case _` over {t} hides a member added later")
                    elif t is not None and all(exactly(m, "builtins.str") for m in members(t)):
                        file.report(n, "string-state", "a set of states matched as plain strings: Enum or Literal")
            case ast.If() if not is_elif(file, n):
                if_chain(file, n)
            case _:
                pass


def is_elif(file: File, n: ast.If) -> bool:
    p = file.parents.get(n)
    return isinstance(p, ast.If) and p.orelse == [n]


def if_chain(file: File, first: ast.If) -> None:
    arms, rest = [first], first.orelse
    while len(rest) == 1 and isinstance(rest[0], ast.If):
        arms.append(rest[0])
        rest = rest[0].orelse
    tests = [t for a in arms if (t := subject_of(a.test))]
    if len(arms) < 2 or len(tests) != len(arms) or len({ast.dump(t[0]) for t in tests}) != 1:
        return
    subject, against = tests[0][0], [v for t in tests for v in t[1]]
    if not isinstance(subject, (ast.Name, ast.Attribute)):
        return
    t = file.type_of(subject)
    kinds = [m for m in members(t) if not isinstance(m, NoneType)]
    if kinds and all(is_state(m) for m in kinds):
        if not ends_in_assert_never(rest):
            file.report(first, "forgotten-case", f"this chain over {t} says nothing about a member added later")
    elif kinds and all(exactly(m, "builtins.str") for m in kinds):
        if all(isinstance(v, ast.Constant) and isinstance(v.value, str) for v in against):
            file.report(first, "string-state", f"`{ast.unparse(subject)}` is a set of states in a str: Enum or Literal")


# --- R:a-value-type-is-frozen-and-validated
def decorator(d: ast.expr) -> str:
    return ast.unparse(d.func if isinstance(d, ast.Call) else d).rpartition(".")[2]


def is_dataclass(c: ast.ClassDef) -> bool:
    return any(decorator(d) == "dataclass" for d in c.decorator_list)


def flag(d: ast.expr, name: str) -> bool:
    return isinstance(d, ast.Call) and any(
        k.arg == name and isinstance(k.value, ast.Constant) and k.value.value is True for k in d.keywords
    )


def records(file: File) -> None:
    for n in ast.walk(file.tree):
        match n:
            case ast.ClassDef() if is_dataclass(n):
                d = next(d for d in n.decorator_list if decorator(d) == "dataclass")
                if flag(d, "unsafe_hash"):
                    file.report(n, "unsafe-hash", f"{n.name}: a hash that can change loses the object in its set")
                if not flag(d, "frozen"):
                    file.report(n, "dataclass-not-frozen", f"{n.name} can become invalid after its check: frozen=True")
                    continue
                for s in n.body:
                    if isinstance(s, ast.AnnAssign) and mutable_annotation(s.annotation):
                        file.report(s, "mutable-field-in-frozen", f"`{ast.unparse(s)}` can still change: tuple, frozenset")
            case ast.Call(func=ast.Attribute(value=ast.Name(id="object"), attr="__setattr__")):
                k = file.class_of(n)
                building = getattr(file.function_of(n), "name", "") in ("__post_init__", "__init__", "__setstate__")
                if not building and (k is None or is_dataclass(k)):
                    file.report(n, "frozen-defeated", "object.__setattr__ outside the constructor changes a frozen value")
            case _:
                pass


MUTABLE_NAMES = "list dict set bytearray deque defaultdict List Dict Set MutableMapping MutableSequence".split()


def mutable_annotation(note: ast.expr) -> bool:
    if isinstance(note, ast.BinOp):
        return mutable_annotation(note.left) or mutable_annotation(note.right)
    head = note.value if isinstance(note, ast.Subscript) else note
    return ast.unparse(head).rpartition(".")[2] in MUTABLE_NAMES


# --- R:a-default-argument-is-evaluated-once: the shape B006 and B008 leave, a name bound to a mutable object
def defaults(file: File) -> None:
    for n in ast.walk(file.tree):
        if isinstance(n, FUNCTIONS) and not isinstance(n, ast.Lambda):
            for d in [*n.args.defaults, *(k for k in n.args.kw_defaults if k)]:
                if isinstance(d, (ast.Name, ast.Attribute)) and is_container(file.type_of(d)):
                    file.report(d, "shared-default", f"default `{ast.unparse(d)}` is one mutable object for every call")


# --- R:a-cached-method-keeps-its-instance
CACHES = {"functools.lru_cache", "functools.cache"}


def caches(file: File) -> None:
    for n in file.walk(ast.FunctionDef, ast.AsyncFunctionDef):
        assert isinstance(n, (ast.FunctionDef, ast.AsyncFunctionDef))
        for d in n.decorator_list:
            target = d.func if isinstance(d, ast.Call) else d
            named = file.targets(target)
            if not named & CACHES:
                continue
            static = any(decorator(x) == "staticmethod" for x in n.decorator_list)
            if isinstance(file.parents[n], ast.ClassDef) and not static:
                file.report(n, "cached-method", f"the cache on `{n.name}` holds every instance")
                continue
            given = [*n.args.posonlyargs, *n.args.args, *n.args.kwonlyargs]
            size = argument(d, "maxsize", 0) if isinstance(d, ast.Call) else None
            if given and ("functools.cache" in named or (size is not None and is_none(size))):
                file.report(n, "endless-cache", f"`{n.name}` keeps every key it ever saw: give maxsize")
            for a in given:
                if a.annotation is not None and not small_key(a.annotation):
                    file.report(n, "cache-holds-argument", f"`{a.arg}: {ast.unparse(a.annotation)}` lives in the cache")


def small_key(note: ast.expr) -> bool:
    """A key that owns nothing but itself. str and bytes pass, though their length is not checked here."""
    if isinstance(note, ast.BinOp):
        return small_key(note.left) and small_key(note.right)
    if isinstance(note, ast.Subscript) and ast.unparse(note.value) in ("tuple", "frozenset"):
        return all(small_key(i) for i in (note.slice.elts if isinstance(note.slice, ast.Tuple) else [note.slice]))
    text = ast.unparse(note)
    plain = ("int", "bool", "float", "str", "bytes", "Path", "date", "UUID", "None", "...")
    return text in plain or text.startswith(("Literal[", "type["))


# --- R:a-closure-binds-the-name-not-the-value: the late code that ruff's B023 leaves out. A generator expression;
# a lambda in filter, map or `key=`, which B023 takes to be used at once; one that is a default; a class in the loop.
EAGER = READS_ALL | {"builtins.next", "math.fsum", "math.prod"}
EAGER_METHODS = ("join", "extend", "extendleft", "update", "writelines")
EAGER_KEY = ("sorted", "min", "max", "sort", "nlargest", "nsmallest", "bisect", "bisect_left", "bisect_right", "insort")


def closures(file: File) -> None:
    for loop in file.walk(ast.For, ast.AsyncFor, ast.While):
        assert isinstance(loop, (ast.For, ast.AsyncFor, ast.While))
        home = file.function_of(loop)
        stored = [n for n in ast.walk(loop) if isinstance(n, ast.Name) and isinstance(n.ctx, ast.Store)]
        bound = {n.id for n in stored if file.function_of(n) is home and not isinstance(file.parents[n], ast.comprehension)}
        for n in ast.walk(loop):
            match n:
                case ast.GeneratorExp() if not used_at_once(file, n):
                    late: list[ast.AST] = [n.elt, *(x for g in n.generators for x in g.ifs), *(g.iter for g in n.generators[1:])]
                case ast.Lambda() if skipped_by_b023(file, n):
                    late = [n.body]
                case ast.FunctionDef() | ast.AsyncFunctionDef() if isinstance(file.parents[n], ast.ClassDef):
                    late = list(n.body)
                case _:
                    continue
            own = {a.arg for a in ast.walk(n) if isinstance(a, ast.arg)}
            own |= {x.id for x in ast.walk(n) if isinstance(x, ast.Name) and isinstance(x.ctx, ast.Store)}
            used = {x.id for e in late for x in ast.walk(e) if isinstance(x, ast.Name)} & bound - own
            if used:
                file.report(n, "late-binding", f"`{', '.join(sorted(used))}` is read when this runs, not now")


def used_at_once(file: File, n: ast.expr) -> bool:
    """The lazy object `n` is read to its end, or thrown away, before the loop goes on."""
    p = file.parents[n]
    match p:
        case ast.For(iter=it) | ast.AsyncFor(iter=it) | ast.comprehension(iter=it):
            return it is n and not isinstance(file.parents.get(p), ast.GeneratorExp)
        case ast.Starred() | ast.YieldFrom() | ast.Return() | ast.Expr() | ast.Compare():
            return True
        case ast.Call():
            if file.callees(p) & {"builtins.filter", "builtins.map", "builtins.enumerate", "builtins.zip", "builtins.iter"}:
                return used_at_once(file, p)
            return bool(file.callees(p) & EAGER) or ast.unparse(p.func).rpartition(".")[2] in EAGER_METHODS
        case _:
            return False


def skipped_by_b023(file: File, n: ast.Lambda) -> bool:
    p = file.parents[n]
    match p:
        case ast.Call() if file.callees(p) & {"builtins.filter", "builtins.map"}:
            return not used_at_once(file, p)
        case ast.keyword(arg="key"):
            call = file.parents[p]
            assert isinstance(call, ast.Call)
            name = ast.unparse(call.func).rpartition(".")[2]
            return name not in EAGER_KEY and not (name == "groupby" and used_at_once(file, call))
        case ast.arguments():
            return True
        case _:
            return False


# --- R:an-exception-survives-pickling: B042 of flake8-bugbear knows an exception by its name, and does not look at
# dataclasses or at the order of the arguments.
def is_exception(file: File, k: ast.ClassDef) -> bool:
    cls = file.classes.get(k.name)
    return isinstance(cls, TypeInfo) and any(c.fullname == "builtins.BaseException" for c in cls.mro)


def exceptions(file: File) -> None:
    for k in file.walk(ast.ClassDef):
        assert isinstance(k, ast.ClassDef)
        methods = {m.name: m for m in k.body if isinstance(m, ast.FunctionDef)}
        if "__reduce__" in methods or not is_exception(file, k):
            continue
        if is_dataclass(k) and "__init__" not in methods:
            file.report(k, "exception-not-rebuilt", f"{k.name}(x=1) is a dataclass: its args stay empty")
        if (init := methods.get("__init__")) is None:
            continue
        a = init.args
        want = [x.arg for x in (*a.posonlyargs, *a.args)][1:] + ([f"*{a.vararg.arg}"] if a.vararg else [])
        given = next(
            (
                [ast.unparse(x) for x in c.args] + [f"{x.arg}=" for x in c.keywords]
                for c in ast.walk(init)
                if isinstance(c, ast.Call) and ast.unparse(c.func) == "super().__init__"
            ),
            None,
        )
        if a.kwonlyargs or a.kwarg or given != want:
            message = f"{k.name}(*e.args) is not the same exception: super().__init__({', '.join(want)})"
            file.report(init, "exception-not-rebuilt", message)


CHECKS = (presence, strings, one_string_for_many, trusted_any, iterators, copies, states, records, defaults, caches, closures, exceptions)
