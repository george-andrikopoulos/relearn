+++
tag = "R:a-type-hint-is-checked-or-it-is-a-comment"
title = "A type annotation is enforced by a strict checker in the gate, or it is a comment"
error_class = "Writing type annotations and treating them as guarantees when the interpreter ignores them at runtime and no type checker runs in the gate -- so a function annotated `-> int` returns `None` on one path, a `str` arrives where a `Path` was annotated, and the annotations drift from the code with nothing to notice, giving reviewers a confidence the program has not earned; or annotating code the checker silently skips because the function is unannotated or the value is `Any`"
home = { kind = "domain", name = "python" }
created = "2026-12-12"
origin = "codified"
status = { kind = "partial", by = "compiler:mypy:no-untyped-def + compiler:mypy:return-value + lint:typed:any-trusted", uncovered = "whether the gate runs the type checker over every file", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the Python set. The Rust and Java disciplines in this corpus lean on a compiler that refuses a wrong program; Python has none, so every type-driven rule in this set depends on this one installing the substitute. It is the Python instance of a guarantee with no reader."
+++

Python evaluates annotations and then ignores them. `def f(x: int) -> str` accepts anything
and returns anything. An annotation becomes a check only when a type checker reads it, and a
checker that does not run in the gate is a reader nobody consults
(`[R:guarantee-needs-a-reader]`).

So the discipline the Rust and Java sets get from their compilers is installed here:

* **A checker runs in the gate, in strict mode** — `mypy --strict`, or pyright with
  `typeCheckingMode = "strict"` — over the whole package, failing the build. Not only in an
  editor, where it is advice; in the gate that blocks the merge.
* **Unannotated means unchecked, and `Any` is contagious.** mypy does not check the body of
  an unannotated function by default, and an `Any` — from an untyped dependency, from
  `json.loads`, from a `# type: ignore` — switches checking off for everything that flows
  from it. Strict mode reports the unannotated functions; `warn_unused_ignores` keeps the
  ignores honest; narrowing at the boundary removes the `Any`.
* **External data is `Any` until parsed.** `json.loads`, `os.environ`, a request body, a CSV
  row: none of these is the type it is annotated as. Parse it at the boundary into a typed
  object and let the interior trust the type (`[R:parse-dont-validate]`,
  `[R:a-value-type-is-frozen-and-validated]`). `typing.cast()` is an assertion the checker
  accepts on your word; it is not a parse.

Under a gating checker, annotations are the closest this language comes to type-driven
design, and the constructs are worth using deliberately: `NewType` for domain identifiers —
it adds no wrapper object at runtime, the value is the underlying `str`, and the checker
still keeps two `NewType`s over `str` apart (`[R:newtype-liberally]`, without the cost
caveat `[R:a-wrapper-type-is-not-free-here]` needs in Java); `Literal` and `Enum` for closed
sets (`[R:a-match-ends-in-assert-never]`); `Final` for constants; `Protocol` for interfaces.

Failure-mode check, for every annotation relied on: **what fails the build if this
annotation is false?** If nothing does, it is documentation, and documentation drifts
(`[R:doc-currency]`).
