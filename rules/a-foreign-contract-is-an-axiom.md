+++
tag = "R:a-foreign-contract-is-an-axiom"
title = "A foreign function's contract is assumed, not proved, and one false axiom voids the whole verdict"
error_class = "Declaring a C function in a Rattle crate with a contract that reads right, or with no clause at all, and treating the result as verified -- when that declaration is taken as an axiom, silence is itself an assumption of safety at any arguments, and a single false one lets the prover prove anything, memory safety included"
home = { kind = "domain", name = "rattle" }
created = "2026-12-21"
origin = "codified"
source = "anthropics/rattle at commit 3237c14 (Initial release, 2026-12-17), rattle/docs/THREAT_MODEL.md (With foreign code, With axioms in proofs) and rattle/docs/THREAT_MODEL_DETAILS.md (With foreign code) -- read 2026-12-21"
status = { kind = "partial", by = "compiler:the prover, axioms = + pack-detector:verdict.sh, axioms.lock", uncovered = "whether each axiom in the committed list is true of the C code", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the Rattle set, four days after the language was released. Omission normally weakens a claim. On a foreign declaration it strengthens one: saying nothing about a raw pointer asserts that the callee touches nothing behind it. The build prints the axioms and stays green, so reading them is the control."
+++

Every foreign function is a hole in the proof, exactly as wide as its declared contract is wrong.

* **Silence is a claim.** A safe foreign function with no clause is assumed to be safe for all
  arguments, to return valid values of its types and not to exit. One that takes a raw pointer with
  no starred clause is assumed to touch nothing there. So with `memset` declared `safe`, a
  caller that passes a `MaybeUninit`'s `as_mut_ptr()` can prove that it kept its old contents.
* **Take a `&mut` where C writes**, or ask for the bytes with `requires*`. Do not pass a bare
  pointer and leave the rest to a comment.
* **Write only what the C documentation guarantees**, called from any threads at once, including on
  an error return. Leave out what merely happens to hold.
* **Read an axiom as the logic means it.** Everything that lets a contract say less than it reads
  (`[R:a-name-in-a-clause-pattern-binds]`) lets an axiom assume **more**.
* **Check the axiom list like a lock file.** The verdict prints every axiom and writes
  `NAME.verdict.axioms`. Commit the expected list and fail CI on any difference. If the file and
  the printed list disagree, the printed one is right.
* **The same applies to `axioms = [..]`** in a build file, such as excluded middle and choice. Every
  dependent crate must list them, and the verdict holds only if they do.
* **The claim gets weaker as well.** With foreign code, the verdict covers MIR and not the
  executable, so the backend's handling of it, the linker and libc are trusted too.

Keep foreign calls in one small crate, so there is one place to read.

Failure-mode check: **for each line of the axiom list, what would I show a sceptic to justify it?**
