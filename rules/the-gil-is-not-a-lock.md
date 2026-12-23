+++
tag = "R:the-gil-is-not-a-lock"
title = "The GIL serialises bytecode, not your invariants: shared state still needs a lock"
error_class = "Treating the global interpreter lock as making threaded code safe -- so a read-modify-write such as `total = total + f(x)`, a check-then-act on a dict, or an update spanning two fields interleaves with another thread and loses updates -- or adding threads to speed up CPU-bound pure-Python work, which the GIL runs one bytecode stream at a time; and on a free-threaded build the remaining accidental safety disappears too"
home = { kind = "domain", name = "python" }
created = "2026-12-12"
origin = "codified"
status = { kind = "partial", by = "type:lib.guarded.Guarded + lint:typed:written-without-its-lock + pack-test:lost_updates", uncovered = "shared state in a class with no lock at all, a check then an act on a dict, and threads used for CPU work", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the Python set. The GIL is the one lock every Python programmer has heard of, which is why it is mistaken for one that protects their data; and the free-threaded interpreter removes it, so code that was correct only by accident of the GIL now has a version of Python on which it is visibly wrong."
+++

The GIL guarantees that one thread executes Python bytecode at a time. It does not guarantee
that **your** operation runs without another thread's in the middle of it. Since 3.10, CPython
switches threads at calls and at the jump back of a loop, so any call between the read and the
write is a place to lose an update.

```python
total = total + price(item)   # read, call, write: another thread can run during the call
if key not in cache:          # check
    cache[key] = build(key)   # act: two threads both build, and one result is lost
```

* **Every read-modify-write or check-then-act on shared state happens under a
  `threading.Lock`**, held in a `with` block that covers the whole invariant — both fields,
  the check and the act. That single operations on built-in containers happen to be atomic in
  CPython (`list.append`, `d[k] = v`) is an implementation detail, not a contract, and it
  covers one operation, never a sequence of them.
* **Prefer not sharing.** A `queue.Queue` between threads, or work handed to an executor that
  returns results, leaves no shared mutable state to protect; one owner per piece of state
  needs no lock at all.
* **Threads do not parallelise CPU-bound Python.** They overlap I/O, because blocking I/O
  releases the GIL. For CPU-bound work use processes (`ProcessPoolExecutor`), or move the loop
  into code that releases the GIL, such as NumPy or a native extension. Measure before
  claiming a speed-up: a threaded CPU-bound version can be slower than the serial one, from
  contention on the GIL itself.
* **A passing test proves nothing on a build with the GIL.** Eight threads that each ran
  `counter += 1` 300,000 times lost nothing on 3.12, 3.14 and 3.15, and a million updates on 3.14t.
  With a call in the middle, the first three lost between 77,000 and 308,000.
  Run the threaded tests on a free-threaded build.

The free-threaded build (PEP 703, `python3.13t` onwards) has no GIL. Code that was correct
only because of it — the unlocked counter that never lost an update — becomes
visibly wrong there. Write as if the GIL did not exist, and the question has one answer on
both builds.

Failure-mode check, for every piece of state two threads can reach: **which lock covers the
whole invariant, and what happens if the switch comes between these two lines?**
