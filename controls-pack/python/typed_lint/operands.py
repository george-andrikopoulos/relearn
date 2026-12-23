"""Checks on what a value is asked: a bool where a number is meant, and an operator that meets a stranger."""

from __future__ import annotations

import ast
from collections.abc import Iterator

from mypy.types import ProperType

from .model import FUNCTIONS, File, exactly, is_a, members, unknown

INTEGERS = ("int", "Integral", "Rational", "Real", "Complex", "Number", "SupportsIndex", "SupportsInt")


# --- R:a-bool-passes-as-an-int
def last_name(node: ast.expr) -> str:
    return node.attr if isinstance(node, ast.Attribute) else node.id if isinstance(node, ast.Name) else ""


def classes_asked(node: ast.expr) -> list[str]:
    """The names in `(int, str)`, `int | str` or `int`. "?" for what is not a written name."""
    match node:
        case ast.Tuple():
            return [n for e in node.elts for n in classes_asked(e)]
        case ast.BinOp(op=ast.BitOr()):
            return classes_asked(node.left) + classes_asked(node.right)
        case _:
            return [last_name(node) or "?"]


def may_be_bool(t: ProperType | None) -> bool:
    return unknown(t) or any(unknown(m) or exactly(m, "builtins.object") or is_a(m, "builtins.bool") for m in members(t))


def asks_for_bool(node: ast.AST, subject: str) -> bool:
    """isinstance(subject, bool), `type(subject) is ..` or `subject is True`, anywhere: the writer has thought of it."""
    match node:
        case ast.Call(func=ast.Name(id="isinstance"), args=[s, kinds]):
            return ast.unparse(s) == subject and any("bool" in n for n in classes_asked(kinds))
        case ast.Compare(left=ast.Call(func=ast.Name(id="type"), args=[s])):
            return ast.unparse(s) == subject
        case ast.Compare(left=s, comparators=[ast.Constant(value=bool())]):
            return ast.unparse(s) == subject
        case ast.Compare(left=s, ops=[ast.In() | ast.NotIn()], comparators=[ast.Tuple(elts=elts) | ast.List(elts=elts) | ast.Set(elts=elts)]):
            return ast.unparse(s) == subject and any(isinstance(e, ast.Constant) and isinstance(e.value, bool) for e in elts)
        case _:
            return False


def numbers(file: File) -> None:
    for call in file.walk(ast.Call):
        match call:
            case ast.Call(func=ast.Name(id="isinstance"), args=[subject, kinds]):
                asked = classes_asked(kinds)
                if not any(k in INTEGERS for k in asked) or any("bool" in k for k in asked) or not may_be_bool(file.type_of(subject)):
                    continue
                around = file.function_of(call) or file.tree
                if isinstance(around, ast.FunctionDef) and around.name in OPERATORS:
                    continue  # `Money(1) + True` is arithmetic, and True counts there
                if not any(asks_for_bool(n, ast.unparse(subject)) for n in ast.walk(around)):
                    file.report(call, "true-passes-as-int", f"`{ast.unparse(call)}` is true for True: refuse bool first, or write `type(x) is int`")
            case _:
                pass
    for m in file.walk(ast.Match):
        assert isinstance(m, ast.Match)
        if not may_be_bool(file.type_of(m.subject)):
            continue
        for case in m.cases:
            taken = [last_name(p.cls) for p in ast.walk(case.pattern) if isinstance(p, ast.MatchClass)]
            if "bool" in taken:
                break
            if any(k in INTEGERS for k in taken):
                file.report(case.pattern, "true-passes-as-int", "`case int()` takes True: put `case bool()` before it")


# --- R:an-operator-returns-notimplemented
ARITHMETIC = "add sub mul matmul truediv floordiv mod divmod pow lshift rshift and xor or".split()
COMPARISON = "eq ne lt le gt ge".split()
OPERATORS = frozenset(f"__{p}{n}__" for n in ARITHMETIC for p in ("", "r", "i")) | {f"__{n}__" for n in COMPARISON}


ANSWERS_FALSE = ("__eq__", "__lt__", "__le__", "__gt__", "__ge__")


def is_not_implemented(node: ast.AST) -> bool:
    return isinstance(node, ast.Name) and node.id == "NotImplemented"


def own(function: ast.FunctionDef) -> Iterator[ast.AST]:
    """The nodes of a function, without those of a function inside it."""
    todo: list[ast.AST] = list(function.body)
    while todo:
        n = todo.pop()
        yield n
        if not isinstance(n, FUNCTIONS):
            todo.extend(ast.iter_child_nodes(n))


def asks_type_of(test: ast.AST, other: str) -> bool:
    """Does `test` depend on the class of `other`?"""
    for n in ast.walk(test):
        match n:
            case ast.Call(func=ast.Name(id="isinstance" | "issubclass" | "type" | "hasattr"), args=[first, *_]):
                if any(isinstance(x, ast.Name) and x.id == other for x in ast.walk(first)):
                    return True
            case ast.Attribute(value=ast.Name(id=name), attr="__class__") if name == other:
                return True
            case _:
                pass
    return False


def is_false(node: ast.expr | None) -> bool:
    return isinstance(node, ast.Constant) and node.value is False


def about_the_type(parent: ast.AST | None, function: ast.FunctionDef, other: str) -> bool:
    """A TypeError may be about a value ("another unit"). Count the one in a branch that asks for the class."""
    asks = any(isinstance(n, ast.If) and asks_type_of(n.test, other) for n in own(function))
    return (parent is function and asks) or (isinstance(parent, ast.If) and asks_type_of(parent.test, other))


def refusals(file: File, function: ast.FunctionDef, other: str) -> Iterator[tuple[ast.AST, str]]:
    """The places where the operator gives its own answer about a stranger."""
    knows = any(is_not_implemented(n) for n in own(function))
    for n in own(function):
        match n:
            case ast.Raise(exc=ast.Call(func=ast.Name(id=name)) | ast.Name(id=name)) if name == "NotImplementedError":
                yield n, "raises NotImplementedError"
            case ast.Raise(exc=ast.Call(func=ast.Name(id="TypeError"))) if not knows and about_the_type(file.parents.get(n), function, other):
                yield n, "raises TypeError"
            case ast.Return(value=ast.BoolOp(op=ast.And(), values=[first, *_])) if function.name in ANSWERS_FALSE and asks_type_of(first, other):
                yield n, "answers False"
            case ast.Return(value=ast.BoolOp(op=ast.Or(), values=[first, *_])) if function.name == "__ne__" and asks_type_of(first, other):
                yield n, "answers True"
            case _:
                pass
    asked = [s for s in own(function) if isinstance(s, ast.If) and asks_type_of(s.test, other)]
    for branch in asked:
        for s in (*branch.body, *branch.orelse):
            if isinstance(s, ast.Return) and isinstance(s.value, ast.Constant) and isinstance(s.value.value, bool):
                yield s, f"answers {s.value.value}"
    last = function.body[-1]
    if asked and isinstance(last, ast.Return) and is_false(last.value):
        yield last, "answers False"


def operators(file: File) -> None:
    for function in file.walk(ast.FunctionDef):
        assert isinstance(function, ast.FunctionDef)
        args = [*function.args.posonlyargs, *function.args.args]
        if function.name not in OPERATORS or len(args) != 2 or not isinstance(file.parents.get(function), ast.ClassDef):
            continue
        other = args[1].arg
        said = False
        for node, what in refusals(file, function, other):
            said = True
            file.report(node, "operator-answers-for-stranger", f"{function.name} {what} for a type it does not know: return NotImplemented, and Python asks the other operand")
        inside = list(own(function))
        reads = any(isinstance(n, ast.Attribute) and isinstance(n.value, ast.Name) and n.value.id == other and n.attr != "__class__" for n in inside)
        asks = any(is_not_implemented(n) or isinstance(n, ast.Try) or (isinstance(n, ast.expr) and asks_type_of(n, other)) for n in inside)
        if reads and not asks and not said:
            file.report(function, "operator-reads-a-stranger", f"{function.name} reads `{other}.x` whatever `{other}` is: AttributeError for a foreign type. Return NotImplemented for it")


def asked_by_name(file: File) -> None:
    """`not self.__eq__(other)`: NotImplemented is not False."""
    for call in file.walk(ast.Call):
        match call:
            case ast.Call(func=ast.Attribute(attr=name)) if name in OPERATORS:
                match file.parents.get(call):
                    case ast.UnaryOp(op=ast.Not()) | ast.BoolOp() | ast.If() | ast.IfExp() | ast.While() | ast.Assert() | ast.comprehension():
                        file.report(call, "not-implemented-tested", f"{name} may answer NotImplemented, which is no bool: write the operator itself")
                    case ast.Call(func=ast.Name(id="bool")):
                        file.report(call, "not-implemented-tested", f"bool() of {name}: it may answer NotImplemented")
                    case _:
                        pass
            case _:
                pass


CHECKS = (numbers, operators, asked_by_name)
