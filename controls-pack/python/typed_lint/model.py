"""One file as the checks see it: the `ast` tree, with the type mypy inferred for each expression.

mypy keeps the type of every expression it checked (`export_types`). Its nodes and the `ast` nodes carry the
same positions, so the two are joined on them. An expression mypy did not check has the type None here, and a
check treats that as "unknown", never as "fine".
"""

from __future__ import annotations

import ast
import os
import re
import tomllib
from collections.abc import Iterator
from dataclasses import dataclass, field
from pathlib import Path

from mypy import build
from mypy.modulefinder import BuildSource
from mypy.nodes import ClassDef, Expression, FakeInfo, MypyFile, Node, RefExpr, TypeInfo
from mypy.options import Options
from mypy.types import (
    AnyType,
    CallableType,
    Instance,
    LiteralType,
    NoneType,
    Overloaded,
    ProperType,
    TupleType,
    TypedDictType,
    TypeType,
    TypeVarType,
    UnionType,
    get_proper_type,
)

ALLOW = re.compile(r"#\s*allow\[([a-z0-9-]+)\]:\s*\S")
type Span = tuple[int, int, int | None, int | None]
FUNCTIONS = (ast.FunctionDef, ast.AsyncFunctionDef, ast.Lambda)
SCOPES = (*FUNCTIONS, ast.ClassDef, ast.Module)


@dataclass(frozen=True, slots=True)
class Finding:
    path: str
    line: int
    check: str
    message: str


@dataclass(frozen=True, slots=True)
class Config:
    """`[tool.typed_lint]` in pyproject.toml."""

    clock: str = "instant.py"  # the one file that may touch datetime.datetime
    native: tuple[str, ...] = ()  # compiled modules, for native-call-per-element
    blocking: tuple[str, ...] = ()  # more names that block, "mydriver.Client."
    disable: tuple[str, ...] = ()

    @staticmethod
    def read(path: Path) -> Config:
        table = tomllib.loads(path.read_text(encoding="utf-8")).get("tool", {}).get("typed_lint", {})
        return Config(**{k: tuple(v) if isinstance(v, list) else v for k, v in table.items()})


@dataclass(slots=True)
class File:
    path: str
    module: str
    tree: ast.Module
    lines: list[str]
    config: Config
    types: dict[Span, ProperType] = field(default_factory=dict[Span, ProperType])
    names: dict[Span, str] = field(default_factory=dict[Span, str])
    classes: dict[str, TypeInfo] = field(default_factory=dict[str, TypeInfo])
    parents: dict[ast.AST, ast.AST] = field(default_factory=dict[ast.AST, ast.AST])
    found: list[Finding] = field(default_factory=list[Finding])

    def report(self, node: ast.AST, check: str, message: str) -> None:
        line = getattr(node, "lineno", 1)
        if check in self.config.disable or check in ALLOW.findall(self.lines[line - 1]):
            return
        finding = Finding(self.path, line, check, message)
        if finding not in self.found:
            self.found.append(finding)

    def type_of(self, node: ast.AST) -> ProperType | None:
        return self.types.get(span(node))

    def walk(self, *kinds: type[ast.AST]) -> Iterator[ast.AST]:
        return (n for n in ast.walk(self.tree) if isinstance(n, kinds))

    def ancestors(self, node: ast.AST) -> Iterator[ast.AST]:
        while node in self.parents:
            node = self.parents[node]
            yield node

    def function_of(self, node: ast.AST) -> ast.AST | None:
        """The innermost function or lambda around `node`; None at module or class level."""
        return next((a for a in self.ancestors(node) if isinstance(a, FUNCTIONS)), None)

    def class_of(self, node: ast.AST) -> ast.ClassDef | None:
        return next((a for a in self.ancestors(node) if isinstance(a, ast.ClassDef)), None)

    def callees(self, call: ast.Call) -> set[str]:
        return self.targets(call.func)

    def targets(self, func: ast.expr) -> set[str]:
        """Full names `func` can mean. A method on a value mypy does not know is "?.method"."""
        if (named := self.names.get(span(func))) and not isinstance(func, ast.Attribute):
            return {named}
        if isinstance(func, ast.Attribute):
            of = self.type_of(func.value)
            owners = {f"{o}.{func.attr}" for m in members(of) if (o := owner(m, func.attr))}
            return owners or ({named} if named else {f"?.{func.attr}"})
        return {f"?.{func.id}"} if isinstance(func, ast.Name) else set()


def span(node: ast.AST) -> Span:
    return (
        getattr(node, "lineno", 0),
        getattr(node, "col_offset", 0),
        getattr(node, "end_lineno", None),
        getattr(node, "end_col_offset", None),
    )


def members(t: ProperType | None) -> list[ProperType]:
    if isinstance(t, UnionType):
        return [m for item in t.items for m in members(get_proper_type(item))]
    return [] if t is None else [t]


def info(t: ProperType | None) -> TypeInfo | None:
    """The class of a value of type `t`."""
    match t:
        case Instance():
            return t.type
        case LiteralType() | TypedDictType():
            return t.fallback.type
        case TupleType():
            return t.partial_fallback.type
        case TypeVarType():
            return info(get_proper_type(t.upper_bound))
        case _:
            return None


def owner(t: ProperType, attribute: str) -> str | None:
    """The class in the mro of `t` that defines `attribute`; for a class object, of its instances."""
    if isinstance(t, CallableType) and t.is_type_obj():
        t = get_proper_type(t.ret_type)
    elif isinstance(t, Overloaded) and t.is_type_obj():
        t = get_proper_type(t.items[0].ret_type)
    elif isinstance(t, TypeType):
        t = get_proper_type(t.item)
    cls = info(t)
    return next((c.fullname for c in cls.mro if attribute in c.names), None) if cls else None


def defines(t: ProperType | None, attribute: str) -> bool:
    cls = info(t)
    return cls is not None and any(attribute in c.names for c in cls.mro)


def is_a(t: ProperType | None, *fullnames: str) -> bool:
    cls = info(t)
    return cls is not None and any(c.fullname in fullnames for c in cls.mro)


def exactly(t: ProperType | None, *fullnames: str) -> bool:
    cls = info(t)
    return cls is not None and cls.fullname in fullnames


def unknown(t: ProperType | None) -> bool:
    return t is None or isinstance(t, AnyType)


def optional(t: ProperType | None) -> bool:
    return any(isinstance(m, NoneType) for m in members(t))


def argument(call: ast.Call, name: str, position: int | None = None) -> ast.expr | None:
    for k in call.keywords:
        if k.arg == name:
            return k.value
    if position is not None and position < len(call.args):
        return call.args[position]
    return None


def splats(call: ast.Call) -> bool:
    return any(k.arg is None for k in call.keywords) or any(isinstance(a, ast.Starred) for a in call.args)


def package_root(path: Path) -> Path:
    """The folder a file's top package is imported from."""
    here = path.resolve().parent
    while (here / "__init__.py").exists():
        here = here.parent
    return here


def module_name(path: Path) -> str:
    parts = path.resolve().relative_to(package_root(path)).with_suffix("").parts
    return ".".join(parts[:-1] if parts[-1] == "__init__" else parts)


class CannotCheck(Exception):
    """The files could not be read, so there is no verdict."""


def load(paths: list[Path], config: Config, python: str | None = None) -> list[File]:
    """Type-check `paths` once and return one File each."""
    found = [p for q in paths for p in (sorted(q.rglob("*.py")) if q.is_dir() else [q])]
    options = Options()
    options.cache_dir = os.environ.get("MYPY_CACHE_DIR", ".mypy_cache")
    options.export_types = options.preserve_asts = True
    options.check_untyped_defs = options.namespace_packages = options.explicit_package_bases = True
    options.incremental = False
    options.ignore_missing_imports = True
    options.python_executable = python
    options.mypy_path = sorted({str(package_root(p)) for p in found})
    sources, seen = list[BuildSource](), dict[str, Path]()
    for p in found:
        name = module_name(p)
        if name in seen:
            name = f"{name}__{len(seen)}"
        seen[name] = p
        sources.append(BuildSource(str(p), name, None))
    try:
        result = build.build(sources, options)
    except build.CompileError as stop:
        raise CannotCheck("\n".join(["mypy could not build", *stop.messages[:5]])) from stop
    by_node = result.types
    files = list[File]()
    for name, path in seen.items():
        text = path.read_text(encoding="utf-8-sig")
        file = File(path.as_posix(), name, ast.parse(text), [*text.splitlines(), ""], config)
        for parent in ast.walk(file.tree):
            for child in ast.iter_child_nodes(parent):
                file.parents[child] = parent
        files.append(file)
    # The type map does not say which file a node is in, so each file's own nodes are collected first.
    for file in files:
        tree = result.files.get(file.module)
        if tree is None:
            continue
        for node in nodes(tree):
            if isinstance(node, ClassDef):
                if not isinstance(node.info, FakeInfo):  # mypy skipped a class it calls unreachable
                    file.classes[node.name] = node.info
            if not isinstance(node, Expression):
                continue
            where = (node.line, node.column, node.end_line, node.end_column)
            if (t := by_node.get(node)) is not None:
                file.types[where] = get_proper_type(t)
            if isinstance(node, RefExpr) and node.fullname:
                file.names[where] = node.fullname
    return files


# Attributes that point across the tree (a name to its definition) and not down it.
_ACROSS = frozenset(("node", "info", "original_def", "analyzed", "names", "fallback", "type_guard", "special_sig"))


def nodes(tree: MypyFile) -> list[Node]:
    """Every node of one file.

    mypy's own visitor is compiled and refuses a subclass written in Python, so this reads the attributes.
    """
    children = dict[type, list[str]]()
    got, seen, todo = list[Node](), set[int](), list[object]([tree])
    while todo:
        node = todo.pop()
        if isinstance(node, (list, tuple)):
            todo.extend(node)
            continue
        if not isinstance(node, Node) or isinstance(node, TypeInfo) or id(node) in seen:
            continue
        seen.add(id(node))
        got.append(node)
        kind = type(node)
        if kind not in children:
            children[kind] = [
                a for a in dir(kind) if not a.startswith("_") and a not in _ACROSS and not callable(getattr(kind, a))
            ]
        for a in children[kind]:
            try:
                value = getattr(node, a)
            except (AttributeError, IndexError, AssertionError):  # a property with nothing behind it yet
                continue
            if isinstance(value, (Node, list, tuple)):
                todo.append(value)
    return got
