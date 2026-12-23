+++
tag = "R:proved-safe-is-not-proved-correct"
title = "A function with no contract is proved free of undefined behaviour, and may still panic, hang or be wrong"
error_class = "Describing a Rattle crate as verified when its functions carry no `ensures`, or when it is Rust code compiled in the Rust dialect -- so a reader takes a proof of memory safety for a proof of correctness, and nobody notices that the claim they care about was never written down"
home = { kind = "domain", name = "rattle" }
created = "2026-12-21"
origin = "codified"
source = "anthropics/rattle at commit 3237c14 (Initial release, 2026-12-17), rattle/docs/GUIDE.md (Starting without proofs, Contracts) and rattle/docs/THREAT_MODEL.md (What a verified build guarantees) -- read 2026-12-21"
status = { kind = "partial", by = "pack-detector:rattle_gate.py silent + compiler:the prover, #![total]", uncovered = "whether an ensures that is there says what the reader cares about", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the Rattle set, four days after the language was released. The easy path in the guide proves a function safe with no contract and no handwritten proof, and then says in the next sentence that it may still panic, run forever or print the wrong answer. The word verified covers both that and a full functional proof."
+++

What a verdict claims is what the contract says, and an empty contract says little:

| Written | Proved |
|---|---|
| nothing | no undefined behaviour, and no IO except through its arguments or a static; **may panic or never return** |
| `#[never_panics]` | and it does not panic |
| `#[total]` | and it terminates, if no thread is starved; so it does no IO |
| `ensures { Q }` | and `Q` holds **if it returns** |
| `#[unconfined]` | it may exit and do any IO, and an unconfined `main` can promise nothing |

* **Report the property, not the word.** "Proved free of undefined behaviour", or "proved to return
  an index that holds the key, and to terminate". Never a bare "verified".
* **`ensures` without `#[total]` is met by an endless loop.** If the answer must arrive, claim both.
* **Marks on generic code are conditional.** `#[total]` on a generic function assumes it of every
  method its bounds supply.
* **Keep the contract off `main` when `main` prints.** `println!` needs `#[unconfined]`. Put the
  claim on the function that `main` calls, or contract the IO itself as
  `rattle/tests/programs/cat` does.
* **The library is mostly proved safe, not specified.** Many methods have no functional contract
  yet, so a claim that depends on one cannot be proved. Read its source before designing around it.

This is `[R:measure-the-claim-not-a-subset]` in the other direction: do not widen a result past
what was checked.

Failure-mode check: **if this function returned a constant, or never returned, which clause would
refuse it?**
