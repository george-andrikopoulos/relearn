+++
tag = "R:a-name-in-a-clause-pattern-binds"
title = "In a clause's pattern a constant, variant or literal can bind a fresh variable: compare with `≡` instead"
error_class = "Writing `Some LIMIT`, `Some 1u8`, `Some Color::Red` or a misspelled constructor in a pattern inside a contract or spec and expecting it to match that value, when AnTT binds a new variable of that name -- so the arm matches every value, the clause claims nothing about the constant, and a wrong body is given a verdict with no warning"
home = { kind = "domain", name = "rattle" }
created = "2026-12-21"
origin = "codified"
source = "anthropics/rattle at commit 3237c14 (Initial release, 2026-12-17), rattle/docs/THREAT_MODEL.md (Known holes, Misleading contracts) and rattle/docs/THREAT_MODEL_DETAILS.md (Contracts that mislead) -- read 2026-12-21"
status = { kind = "partial", by = "pack-detector:rattle_gate.py patterns", uncovered = "whether a lower-case or misspelled name in a pattern was meant to match", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the Rattle set, four days after the language was released. It is the example the threat model itself chooses for a contract that misleads. Rust resolves a constant in a pattern to a comparison, so the habit is correct one file away and silently vacuous here."
+++

In Rust, a constant in a pattern compares. In a Rattle clause, which is AnTT, a name that is not a
constructor in scope **binds**:

| In a clause | What it matches |
|---|---|
| `Some LIMIT ↦ ..` | any `Some`, its content now called `LIMIT` |
| `Some 1u8 ↦ ..`, `Some -1 ↦ ..`, `Some 'a' ↦ ..` | any `Some`: a suffix, a sign or quotes make it a name |
| `Some Color::Red ↦ ..` on an `Option<&Color>` | any `Some`: the value is a reference, not the enum |
| `x∷[]` with no spaces | any list: it is one variable |
| a constructor misspelled or not imported, after the first case | everything left: it is a variable |

* **Compare, don't match, against a known value**: `result ≡ Some types.LIMIT`, or bind on purpose
  and then compare, `Some k ↦ k ≡ types.LIMIT`.
* **Constants come from `types`**, by module path: the crate root's is `types.LIMIT`, a module's is
  `types.window-LIMIT`. `types.LIMIT` written inside `window` is still the root's.
* **Write a constructor by its path**, `types.Green`. A misspelled path is an error in any case; a
  misspelled bare name is refused only in the first.
* **Put spaces around every operator**, in patterns and in expressions. `n+1` is a name.
* **Suspect the arm that proved for free.** Nothing warns, so the test is
  `[R:break-the-body-to-test-the-contract]`: return the wrong constant and expect a refusal.

Failure-mode check, for every name in a clause's pattern: **did I mean to introduce it, or to
compare with it?**
