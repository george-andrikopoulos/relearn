---
name: domain-java
description: "Engineering discipline for working in java. Covers: a speculated path deoptimises when the input changes; a case change names its locale; a map function leaves the map alone; a permit is given back once on every path; a repeating task catches its own errors; a view is not a copy; a wrapper type is not free here; an int sum wraps without a word; an interrupt is passed on; close what you open; design for inheritance or forbid it; elapsed time is a nanotime difference; equality is one contract; exceptions name what failed; identity is not equality for boxes; no reference to internals escapes; null is not a value; publish safely or not at all; seal the alternatives; serializable is a second constructor"
---

# domain: java rules

## Text for a machine is made with Locale.ROOT [R:a-case-change-names-its-locale]

> Partly held by lint:LocaleLeftOut + lint:DefaultLocale where the controls pack is installed; a program's own text that is given Locale.getDefault() by name is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits kafka c9e355086b, 9d71489ff0; netty b9eaceaf6, e6d7cf793; pgjdbc c4b21e4c; jetty.project 145e4bee71, cbe543c77e; quarkus 45840fb8c9; junit5 347e3119d; neo4j f96ac2f0144; tomcat 5d651e4949; jedis 81caef76; grpc-java 0e45e0404; micrometer 0e6575627 -- read 2026-12-23.

The short forms use the locale of the computer they run on. Your test computer hides it.

```java
Method.valueOf("info".toUpperCase());              // tr-TR: no enum constant, the I has a dot
Method.valueOf("info".toUpperCase(Locale.ROOT));   // INFO everywhere

String.format("i=%d", 4096);                       // ar-EG: i= and four Arabic digits
"i=" + 4096;                                       // i=4096 everywhere
```

* **Give `toLowerCase` and `toUpperCase` a locale each time.** `Locale.ROOT` for keywords, headers, enum
  names, file extensions and map keys. The user's own locale for text that a person reads.
* **Compare with `equalsIgnoreCase`** where you only compare. It does not use a locale.
  It does accept two letters from outside ASCII, the dotless i and the Kelvin sign, for `i` and `k`.
* **`String.format` and `formatted` change numbers too.** `%d` takes the digits of the locale and `%.1f` its
  decimal sign: `1,5` in German. `%s` and `%x` do not.
* **`DecimalFormat` takes `DecimalFormatSymbols.getInstance(Locale.ROOT)`** when a program reads the result.
* **Let the build find it**: Error Prone `StringCaseLocaleUsage` for the case change and `DefaultLocale` for
  the formats. Neither is on by default at error level, and neither sees `String::toUpperCase` or `printf`.
* **Run the tests once with `-Duser.language=tr -Duser.country=TR`**, and once with `ar` and `EG`.

Failure-mode check: **who reads this text next, a person or a program?**

The same mistake with character sets is `[R:open-names-its-encoding]`.

## The function you give computeIfAbsent does not touch the map [R:a-map-function-leaves-the-map-alone]

> Partly held by type:OnceMap + lint:MapFunctionTouchesMap + lint:MapFunctionRunsForeignCode where the controls pack is installed; a function that reaches the map through a field or another class, or waits for a key another thread holds is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits spring-framework f5d36aa47a; trino 8a6390c245; pulsar 344905f136; junit5 f29de38d1; elasticsearch b154c843065 -- read 2026-12-23.

`ConcurrentHashMap` runs your function while it holds the lock on that part of the table.

```java
Long fib(int n) { return n < 2 ? n : memo.computeIfAbsent(n, k -> fib(k - 1) + fib(k - 2)); }
// ConcurrentHashMap: IllegalStateException: Recursive update.  HashMap: ConcurrentModificationException

Long fib(int n) {
    if (n < 2) return (long) n;
    Long known = memo.get(n);
    if (known != null) return known;
    long v = fib(n - 1) + fib(n - 2);      // worked out first, outside the map
    memo.putIfAbsent(n, v);
    return v;
}
```

* **Work the value out first, then call `putIfAbsent`**, where doing the work twice does no harm.
  Where the value is an object that others share, use what `putIfAbsent` returns: if it is not null, another
  thread won, and yours is not in the map.
* **Where the work may run only once, store a future.** Put a new `CompletableFuture` with `putIfAbsent`; the
  thread that won completes it, outside the map. The same key asked for again inside its own load still
  waits for itself.
* **It fails only for some keys.** Two keys clash when they share a bin, so a test with other names passes.
* **Two threads can stop each other.** One computes key 1 and asks for 2, the other computes 2 and asks for
  1. Both stood still, with no exception.
* **A slow function blocks other keys.** A `put` of a different key waited the full 500 ms of a load.
* **A callback on a future that is already complete runs at once**, inside your function. A cleanup that
  removes the key then fails unseen, and the failed future stays in the map. Pulsar moved its cleanup to
  `exceptionallyAsync`.
* **Keep to the value.** `map.merge(k, 1, Integer::sum)` and `computeIfAbsent(k, x -> new ArrayList<>())` are
  what these methods are for.

Failure-mode check: **does this function, or anything it calls, reach the same map or wait for a thread?**

The general rule is `[R:only-your-own-code-runs-under-a-lock]`.

## A permit, a lock or a pool slot is given back once, on every path out [R:a-permit-is-given-back-once-on-every-path]

> Partly held by type:Permit + lint:RawSemaphore + lint:ReleaseMayNotRun where the controls pack is installed; a slot that a counter, a lock, a callback or a library pool keeps is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits spring-framework 14579b7848; resilience4j 2f3d998c; redisson c1b02f29e; netty 430fdff6b, 21dd89eb6, da4c183d9; pulsar 5be997af1b; pgjdbc b5080e76; tomcat babbe9deb1, eb0a043e66; trino 414730194e; kafka 446b071a2e, 2cf3c3ad9b; elasticsearch e4bc1f8e93e; vert.x 802eb446c; jetty.project 5b0427f9cc; logging-log4j2 6c9418ff4; caffeine 21e94dd1 -- read 2026-12-23.

A leaked permit makes no noise. The service loses one slot for each failure, and stops at the last one.

```java
sem.acquire();
pool.execute(() -> { try { work(); } finally { sem.release(); } });   // refused: 0 of 1 left, for ever

sem.acquire();                       // outside the try: if it throws, there is nothing to give back
try {
    work();
} finally {
    sem.release();
}
```

* **Put the acquire directly before the `try`**, with nothing between them. Inside the `try`, an interrupted
  `acquire()` still runs the `finally`, and a semaphore of one then holds two. With a lock the `unlock()`
  throws `IllegalMonitorStateException`, and the caller never sees the interrupt.
* **Until the task has started, the permit is yours.** `execute` can refuse, and `Thread.start` can throw
  `OutOfMemoryError`. Catch `Throwable` there, give the permit back, and throw it on.
* **Give it back once.** If the executor runs the task in the caller, the task and your `catch` both release.
  Put the permit in an object whose `close()` works once.
* **Release in `whenComplete` or `doFinally`**, not in `thenApply` or `doAfterTerminate`. A failure skips the
  first, a cancel the second. Attach it to the source: if somebody cancels the future that `whenComplete`
  returned, the release never runs.
* **Code you were given can throw**: a predicate, a listener, a ticker. Resilience4j and Caffeine each lost
  a slot there.
* **Decide once whether you took it.** Tomcat asked the configuration at `lock()` and again at `unlock()`,
  and somebody changed it in between.
* **Test it**: refuse the task, throw from the callback, cancel the wait, and assert `availablePermits()`.

```java
public final class Permit implements AutoCloseable {
    private final Semaphore from;
    private final AtomicBoolean open = new AtomicBoolean(true);
    private Permit(Semaphore from) { this.from = from; }
    @MustBeClosed public static Permit take(Semaphore s) throws InterruptedException {
        s.acquire();
        return new Permit(s);
    }
    @Override public void close() { if (open.compareAndSet(true, false)) from.release(); }
}
```

With `try (Permit p = Permit.take(sem))` the compiler writes the release, and Error Prone's `MustBeClosed`
refuses a `take` outside a `try`.

Failure-mode check: **if the next line throws, or never runs, who gives this back?**

For streams and connections see `[R:close-what-you-open]`; for the interrupted wait,
`[R:an-interrupt-is-passed-on]`. The Go cousin is `[R:a-failed-step-releases-what-came-before]`.

## A repeating task that throws once never runs again [R:a-repeating-task-catches-its-own-errors]

> Held by lint:RawSchedule where the controls pack is installed; elsewhere by this instruction alone.

> Written down from Commits kafka 6145974fef; micrometer 175cc7b58; jedis 6e5a3934; resilience4j bdae34ae; jetty.project c07bab8a05 -- read 2026-12-23.

The executor keeps the exception in the `ScheduledFuture` and cancels the rest. Nobody reads that future.

```java
timer.scheduleAtFixedRate(this::push, 0, 10, SECONDS);   // throws on run 3: 3 runs, no log line

timer.scheduleAtFixedRate(() -> {
    try {
        push();
    } catch (Throwable t) {
        log.error("push failed, next try in 10 s", t);
    }
}, 0, 10, SECONDS);
```

* **Catch inside the task, around all of it.** Log the failure and return: the next run is the retry.
* **Catch `Throwable` here.** An `Error` ends the schedule as well, and `catch (Exception e)` misses it. This
  is the outer edge of a thread, the one place where so wide a catch is right.
* **Do not use `java.util.Timer`.** One task that throws ends its thread, and with it every other task. The
  next `schedule` call fails with "Timer already cancelled".
* **A listener that the task calls is part of the task.** In Jedis the listener threw, not the check.
* **Report the last success, not only the errors.** A number that stops moving is what a dead task looks like.
* **`submit()` hides an exception in the same way.** Use `execute()` if you will not read the future. Error
  Prone's `FutureReturnValueIgnored` finds both.
* **Test it**: throw on the second run, and assert a third.

Failure-mode check: **after this task fails once, what makes it run again?**

For a worker that others wait for see `[R:a-worker-that-stops-tells-its-waiters]`; for the narrow catch
everywhere else, `[R:exceptions-name-what-failed]`.

## A path optimised on yesterday's inputs deoptimises when today's arrive [R:a-speculated-path-deoptimises-when-the-input-changes]

> Written down from Aleksey Shipilev, "JVM Anatomy Quarks", on profile pollution, inlining and deoptimisation; HotSpot's uncommon-trap mechanism; corrected 2026-12-23 on JDK 25, from one run of a path warmed with and without the unusual input.

A JIT does not compile your code. It compiles a bet about your code, and the bet is settled at the
moment it stops being true.

HotSpot compiles on profile, and each assumption gets a cheap guard:

| The profile says | So the compiled code |
|---|---|
| this call site has seen one receiver type | inlines it |
| this branch has never been taken | does not contain it |
| this field has never been null | skips the check |
| no subclass has been loaded | assumes there is none |

When a guard fails, the frame is deoptimised: an uncommon trap, interpreter frames rebuilt from the
compiled ones, interpreted execution, and a wait to be recompiled with the new profile.

The assumptions break when the input changes: the unusual order type, the first exception of the day, a
new venue's message format, a second implementation of an interface loaded at hour six. So the path's
worst latency lands on its least ordinary event, which is generally the event that mattered most.

* **Warm the path with the unusual cases as well as the common ones.** A warm-up built only from
  typical traffic produces a profile that typical traffic confirms and atypical traffic destroys. Load
  tests with average traffic reproduce none of this.
* **Keep hot call sites monomorphic, on purpose.** A megamorphic interface call on the hot path is a
  permanent inlining barrier, not a one-off trap.
* **Load the classes the path will need before the path is live.**
* **Treat a lambda or a dynamic call site added to a hot path as a new profile**, to be earned again.
* **Leave JFR on to record deoptimisations.** They are silent by default: nothing is logged, no metric
  moves, and the only trace is a latency outlier that looks like a collection pause or a scheduling
  delay. `-XX:+PrintCompilation` also says what happened, at more overhead. So does
  `-XX:+UnlockDiagnosticVMOptions -XX:+TraceDeoptimization`; without the first flag the JVM does not start.
* **Expect the first unusual input to cost a thousand times the usual one.** A path of 100 ns took 178 µs on
  its first negative number. Warmed with both kinds it took 2 µs.

Failure-mode check: **what has the JIT assumed about this path, and what happens the first time one of
those assumptions is false?** If nobody knows what was assumed, that is the finding. The assumptions
are readable, and reading them is the work.

Matching the warm-up to the traffic is `[R:a-measurement-matches-the-regime-it-reports]`.

## A collection view is a window onto someone else's data [R:a-view-is-not-a-copy]

> Partly held by lint:FixedCollectionChanged + lint:ViewKept where the controls pack is installed; a view that is returned or handed on, and a map walked while a callback changes it is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Corrected 2026-12-23 on JDK 25, from each factory method named here.

Know whether you are holding data or a window onto data. The static type is `List<T>`
either way and will never tell you.

The library returns views far more often than most code assumes, and each has its own way
of surprising:

* **`Arrays.asList(a)`** is a fixed-size wrapper *over the array*. `set` writes through to
  the array; `add` and `remove` throw `UnsupportedOperationException`. `List.of(...)` is
  immutable and independent, and is usually what was meant.
* **`list.subList(from, to)`** is a live window. Writes go through, and any structural
  change to the parent makes the sublist throw `ConcurrentModificationException` on its
  next use — including the common idiom of taking a sublist and then clearing the parent.
* **`map.keySet()`, `values()`, `entrySet()`** are views. `keySet().remove(k)` removes the
  entry from the map. That is occasionally what you want and always worth being deliberate
  about.
* **`Collections.unmodifiableList(l)`** wraps without copying: the wrapper refuses writes
  and the original still works, so it defends against the caller and not against you. It
  is not a defensive copy, which is why `[R:no-reference-to-internals-escapes]` reaches for
  `List.copyOf` instead.
* **`List.copyOf(l)`** is the copy. It refuses a `null` element with a `NullPointerException`.
* **`Stream.toList()`** is unmodifiable; **`collect(Collectors.toList())`** gives no such
  guarantee and may or may not be. Do not rely on either being mutable.

So state which you want at the point you create it. `List.copyOf` when the receiver must be
independent, the view when sharing is the intent and the lifetime is short. A view stored
in a field is the shape to look at hardest: it outlives the expression that made it, and
the backing collection can change under it at any point afterwards.

The same distinction governs iteration. Modifying a collection while iterating it usually throws
`ConcurrentModificationException` even single-threaded, because the iterator is a view too. Not
always: remove the last but one element of an `ArrayList` and the loop ends early, without a word
— use `removeIf`, or iterate a copy, or collect the removals and apply them after.

Failure-mode check, for any collection received or returned: **if somebody writes to this,
what else changes?** If you cannot answer without opening the factory method's Javadoc,
copy it.

## A wrapper type costs an object until escape analysis removes it [R:a-wrapper-type-is-not-free-here]

> Partly held by pack-test:Allocation + lint:HotPathAllocates where the controls pack is installed; a hot path that nobody marked or measured is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Corrected 2026-12-23 on JDK 25, from an allocation count of five shapes.

Give domain concepts their own types here too — an `OrderId` that cannot be passed where
an `AccountId` belongs is worth as much in Java as anywhere. But do not carry over the
*cost* argument with the *design* argument, because only one of them travels.

In Rust a newtype is a compile-time construct: `struct OrderId(u64)` is a `u64` at run
time and the compiler proves it. In Java, `record OrderId(long value)` is an **object** —
a header, a field, a reference to chase, and a separate cache line from whatever pointed
at it. The JIT can remove it: escape analysis plus scalar replacement will flatten a
wrapper that provably does not escape its compilation unit, which covers a great deal of
ordinary code. What it does not cover is the case you care about — a wrapper stored in a
field, put in a collection, handed across a method the JIT declined to inline, or in an
array, where `OrderId[]` is an array of pointers and `long[]` is an array of numbers.

So the discipline splits by where the value lives:

* **At an API boundary, and anywhere correctness is the concern**, use the wrapper. The
  swapped-argument bug it prevents is worth an allocation the JIT will usually remove
  anyway.
* **Inside a hot loop, in a large array, or in a per-message structure**, measure before
  assuming the wrapper vanished. This is `[R:verify-the-abstraction-compiled-away]`
  arriving in a language where the optimiser's decision is dynamic. Ask
  `ThreadMXBean.getCurrentThreadAllocatedBytes()` before and after, or a JFR allocation profile, and
  `-XX:+UnlockDiagnosticVMOptions -XX:+PrintInlining` for the reason. The escape-analysis printout
  exists only in a debug build of the JVM. The answer can differ between runs of the same binary.
  On JDK 25 a wrapper used and dropped cost 0 bytes, one stored in a field 24, and one in an
  `OrderId[]` 28 against 8 in a `long[]`.
* **Where it does not vanish and the budget is real**, keep the primitive and put the
  safety somewhere that costs nothing — a named parameter, a builder, a static factory
  whose signature cannot be called wrongly.

The version of this rule that is coming is worth knowing about rather than waiting for:
Project Valhalla's value classes are designed to make exactly this wrapper flatten by
specification instead of by the optimiser's discretion. Until the code runs on a JVM where
that is true, the cost is dynamic and must be measured rather than assumed.

Failure-mode check, before wrapping a primitive on a path with a budget: **does this
object still exist after the JIT has finished, and what told me?** "It is just a wrapper"
is the Rust answer, and it is the one that does not transfer.

## Widen before you multiply or add, and test a limit by subtraction [R:an-int-sum-wraps-without-a-word]

> Partly held by lint:SumCompared + lint:NarrowCalculation + lint:MathAbsoluteNegative + lint:BadComparable where the controls pack is installed; a running total, a sum handed to a method, a product kept in one type, and a sum of longs is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits tomcat 05de4e7a6f; lettuce 3acddf50, d87474ff; lucene 8506598d7a; flink ea273d29db; pulsar aed1fec3b9 -- read 2026-12-23.

Java integers wrap without an error. The type you assign to does not matter, only that of the operands.

```java
long ms = days * 24 * 60 * 60 * 1000;            // int days = 30 gives -1702967296
long ms = (long) days * 24 * 60 * 60 * 1000;     // 2592000000

if (end + count > limit) grow();                 // false when the sum wrapped: -1794967296
if (count > limit - end) grow();                 // true

long wait = Math.min((long) (1000 * Math.pow(2, 70)) + 500, 60_000);     // negative
```

* **Cast the first operand, not the result.** `(long) (a * b)` widens after the damage.
* **Compare by subtraction** when both sides are known not to be negative.
* **Treat `Integer.MAX_VALUE` as "no limit".** Adding 5 to that setting gave a negative limit, which even an
  empty queue exceeds (lettuce 3acddf50).
* **Cap a delay before you add to it** (`[R:a-wait-is-capped-before-it-grows]`). A cast from `double` stops at
  the maximum, and the next addition wraps.
* **Use `Math.addExact`, `multiplyExact` and `toIntExact`** where a wrap is a bug. They throw. A plain
  `(int) (1L << 32)` is 0.
* **Never compare by `x - y`.** It sorted 2000000000 before -2000000000. Write `Integer.compare`.
* **Use `Math.floorMod` for a slot from a hash.** `Math.abs(Integer.MIN_VALUE)` is negative.
* **Let `Duration` and `TimeUnit` do the units**, and test with the largest setting you accept.

Failure-mode check: **with the largest values that can arrive here, is every step still in range?**

This ran on JDK 25. Go says the same in `[R:an-integer-conversion-wraps-silently]`.

## When you catch an interrupt, throw it on or set the flag again [R:an-interrupt-is-passed-on]

> Partly held by lint:InterruptForgotten + lint:InterruptedExceptionSwallowed where the controls pack is installed; an interrupt inside another exception or under catch (Throwable), and the permits and locks the interrupted path holds is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits netty 7ba7da0f0; caffeine 9aee1dfb, c6bbcd0d; guava 8f0350a21; spring-framework 7565c51dc5, 66125a569e; kafka f51696cdbe, 1fd9dd5805; redisson 2644b2b57, c1b02f29e, f96b1e409; agrona 853c1dbd; elasticsearch b93625360f7, 4e553c2eae7; tomcat 208f0e537a, d9cb0b0635 -- read 2026-12-23.

Throwing `InterruptedException` clears the thread's flag. If you catch it and go on, nobody above you can
see that the thread was asked to stop.

```java
try {
    item = queue.take();
} catch (InterruptedException e) {
    Thread.currentThread().interrupt();   // the flag is back for the caller
    return Optional.empty();              // and this method stops
}
```

* **Declare `throws InterruptedException`** if you can. Restore the flag where the signature does not allow
  that.
* **`catch (Exception e)` and `catch (Throwable t)` catch it too.** Guava, Caffeine and Spring had missed
  it there. Test for it before you log.
* **Do not go round a loop again with the flag set.** The next blocking call throws at once: 28,000 turns in
  100 ms. Tomcat's pool never closed that way. Leave the loop, or remember the interrupt and restore the flag
  after it.
* **`LockSupport.park()` returns on an interrupt without an exception**, and at once every time after that,
  because the flag stays set. Check the condition and the flag.
* **Never interrupt a thread that reads a shared `FileChannel`.** The interrupt closes the channel for every
  reader. Elasticsearch did it with `shutdownNow()`; `shutdown()` lets the read finish.
* **Undo what you took.** After an interrupted wait, ask whether the permit, the lock or the renewal timer
  may still arrive, and give it back if it does (`[R:a-permit-is-given-back-once-on-every-path]`).
* **Cleanup that blocks fails under a set flag.** Kafka's `close()` gave up after one poll, and
  `ExecutorService.close()` interrupts the tasks it was to wait for. Clear the flag, close, then restore it.
* **A callback from outside can throw it unchecked**, from Kotlin or a sneaky throw. Guard the call.
* **`cancel(true)` on a `CompletableFuture` interrupts nobody.** The task runs on. The `Future` that
  `ExecutorService.submit` returns does interrupt it.
* **Test with `Thread.currentThread().interrupt()` before the call**, and assert the flag after it.

Failure-mode check: **after this catch block, how does the code above learn that it must stop?**

Error Prone's `InterruptedExceptionSwallowed` finds the wide catch and says nothing about an empty
`catch (InterruptedException e)`. Which exceptions to catch is `[R:exceptions-name-what-failed]`. The Rust
and Python cousins are `[R:a-dropped-future-stops-at-its-await]` and
`[R:a-cancelled-await-leaves-shared-state-whole]`.

## A resource is closed by the construct that opened it, on every path [R:close-what-you-open]

> Partly held by lint:ecj-resource-analysis + lint:ResourceInArgument where the controls pack is installed; a resource opened in one statement and left open when the next one throws, and one kept in a field is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits netty 9dde43000; kafka 412363e818 -- read 2026-12-23, for what was added that day; corrected 2026-12-23 on JDK 25, from commit elasticsearch edd388ef635.

Open a resource in a `try`-with-resources header and nowhere else. The construct closes on
every exit, in reverse order, and — the part a hand-written `finally` cannot do — it keeps
the original exception when the close also fails.

```java
try (var conn = pool.take(); var stmt = conn.prepare(sql)) {
    return stmt.execute();
}
```

The failure that a `finally` block introduces is worth stating plainly because it looks
correct. If the body throws and `close()` also throws, the `finally`'s exception replaces
the body's: the program reports a failure to close a connection and says nothing about the
query that failed first. Try-with-resources instead **suppresses** the close failure and
attaches it to the original, so both survive and the cause is the one you wanted. A leak
costs you a handle; a lost cause costs you the investigation.

Cases where the construct does not apply and the discipline still does:

* **A resource whose lifetime is a field**, not a block — a pool, a client, an executor.
  The owning object becomes `AutoCloseable` and the discipline moves up a level; the thing
  to refuse is a field that is opened and never closed by anyone in particular.
* **A resource you hand on.** Until the new owner has it, it is yours: if the constructor that should
  take it throws, close it. Netty lost an accepted socket that way (9dde43000), and Kafka a remote
  stream whose `finally` tested the wrong condition (412363e818).
* **An `ExecutorService`** is `AutoCloseable` since JDK 19: `close()` stops new tasks and waits for the
  running ones, without a limit. Where the wait needs one, `shutdown()` then `awaitTermination()` then
  `shutdownNow()` is the sequence. With none of them, idle non-daemon threads hold the JVM up; `shutdown()`
  alone lets it exit, and waits for nobody.
* **Two resources, two variables.** In `try (var w = new Wrapper(new FileInputStream(f)))` nobody closes the
  file if the wrapper's constructor throws.
* **A constructor that has opened something and then fails** closes it itself: the caller has no object to
  close. Elasticsearch leaked an index store this way (edd388ef635).
* **A `Stream` over a file** (`Files.lines`, `list`, `walk`, `find`) holds a handle and must be
  closed. It looks exactly like the ones that need no closing. Error Prone's `StreamResourceLeak` finds it.

Do not reach for a finalizer or `Cleaner` as the primary mechanism. They run at an
unspecified time or never, and they exist to catch the case where the discipline already
failed.

Failure-mode check, for every resource: **which construct closes this if the next line
throws?** If the answer is a `close()` call further down the method, nothing does.

## A class is final, or its inheritance is designed and documented [R:design-for-inheritance-or-forbid-it]

> Partly held by lint:ClassLeftOpen + compiler:this-escape where the controls pack is installed; whether an open class describes its own self-use correctly is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Corrected 2026-12-23 on JDK 25, from JEP 513, and an override called from a constructor.

Make the class `final` unless you have designed for a subclass, and if you have, say
exactly what a subclass may override and what it must not.

Inheritance is not the reuse mechanism it looks like. A subclass depends on which of the
superclass's methods call which others — `addAll` calling `add` is the canonical example
— and that is an implementation detail the superclass is entitled to change in a patch
release. So a working subclass breaks when the parent is refactored, without either author
doing anything wrong. Composition does not have this property: a wrapper depends on the
public contract and nothing else.

The constructor case is worse than fragile, it is broken from the start. A constructor
that calls an overridable method runs the subclass's override **before the subclass's own
fields are assigned**, so the override sees `null` and `0` in fields it declared `final`
and initialised. (A constant such as `final int n = 5` is copied in by the compiler and hides
the bug in a test.) By default nothing warns; `javac -Xlint:this-escape` does, for a public class
that others can extend. Since JDK 25 the subclass may assign its fields before `super()`, and then
the override sees them. This is the same publication hazard
`[R:no-reference-to-internals-escapes]` names as `this` escaping, reached by a route that
looks like ordinary method dispatch — and `[R:publish-safely-or-not-at-all]` is why it
matters even when there is only one thread.

So:

* **`final` by default** on classes, and on any method a subclass has no business
  replacing. Sealing (`[R:seal-the-alternatives]`) is the stronger form where the set of
  subtypes is closed and known.
* **Never call an overridable method from a constructor**, an initialiser, or `clone()` or
  `readObject()`, which are constructors wearing other names.
* **If a class is designed for inheritance**, document the self-use: which methods call
  which, which are safe to override, what a subclass must call. That documentation is part
  of the contract, and the cost of it is the honest reason most classes should be `final`
  instead.
* **Prefer composition.** A wrapper that holds the instance and forwards is longer to
  write, immune to the parent's internals, and the thing to reach for when the motivation
  was reuse rather than substitutability.

Failure-mode check, for every non-final class: **which of my methods call each other, and
would a subclass overriding one of them still be correct after I reorder them?** If that
cannot be answered, the class was extensible by accident.

## Measure elapsed time with System.nanoTime(), and compare by subtracting [R:elapsed-time-is-a-nanotime-difference]

> Partly held by type:Deadline + lint:RawClock where the controls pack is installed; a time that arrives as a number from a file, a library or another host is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits kafka dedacd06e4; netty 985656314; tomcat 4e27e0086f, 363edc980c; jetty.project c34483e52b; flink 3c789bf937; elasticsearch ea7df12e5ea; grpc-java bd87b3f73 -- read 2026-12-23.

The wall clock is set, corrected and stopped with the virtual machine. `nanoTime` only counts.

```java
long start = System.nanoTime();
work();
Duration took = Duration.ofNanos(System.nanoTime() - start);

if (System.nanoTime() - deadline >= 0) { ... }   // right
if (System.nanoTime() >= deadline) { ... }       // wrong once the counter has wrapped
```

* **Use `nanoTime` for timeouts, retries, rates and measurements.** `currentTimeMillis` and `Instant.now()`
  say when something happened, for a log or a person.
* **Subtract first, then compare with zero.** The value starts anywhere, also below zero, and may wrap.
  With a start 5 below `Long.MAX_VALUE`, `a < b` is false for a `b` 10 later, and `a - b < 0` is true.
* **0 is an ordinary value of it.** Do not use it for "not started".
* **Never store it or send it.** It means nothing in another process.
* **Expect a difference of 0.** The clock of the machine may be coarse. Do not divide by it unchecked.
* **For time that must survive a restart, store the wall-clock instant**, and accept that it may jump.
* **Pass the clock in** as a `LongSupplier`, and a test needs no `sleep`.

Failure-mode check: **if the clock were set back one hour now, what would this code do?**

Python and JavaScript say the same in `[R:a-datetime-carries-its-zone]` and
`[R:a-date-string-says-its-zone]`. No sentinel value: `[R:no-sentinel-values]`.

## equals and hashCode are one decision, and a mutable key breaks both [R:equality-is-one-contract]

> Partly held by lint:EqualsHashCode + lint:MutableKey + pack-property:EqualityLaws where the controls pack is installed; a class used as a value that has no equals, and a key whose mutable part is a type from a library is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Corrected 2026-12-23 on JDK 25, from commits lucene fadd63e0eb, pulsar f56ae72565.

Decide equality once, implement both halves in the same change, and derive them from
fields that cannot change while the object is reachable from a collection.

The contract is mechanical: equal objects must have equal hash codes. Break it and a
`HashMap` looks in the wrong bucket, so `get` returns null for a key it contains and
`remove` cannot find an entry to remove -- a leak whose size grows with traffic. At run time
nothing detects this. The compiler can: `javac -Xlint:overrides` reports `equals` without
`hashCode`, and `-Werror` makes it a stop.
The collection is behaving exactly as specified; the specification was
handed an object that lied.

The mutable-key half is the one that survives review, because the class is correct when
it is written and becomes wrong when someone adds a setter. An object whose `hashCode`
depends on a field that is later mutated has moved bucket without the map being told, and
is now unreachable through the very key it is filed under. **So a type used as a key is
immutable, or it is not used as a key.** A `record` gives you both halves generated from
the components and final fields by construction, which is why it is the default shape for
a value type and why hand-writing these two methods should feel like a decision rather
than boilerplate.

**A record is only as good as its components.** Two records with equal `byte[]` components are not
equal, because arrays compare by identity. A record with a list in it is lost from its set as soon
as the list grows.

Two more that follow from the same contract and are worth stating because each has its
own way of going wrong:

* **`compareTo` must agree with `equals`** wherever the type reaches a `TreeMap` or a
  sorted set, which use ordering and never call `equals` at all. A comparator saying two
  objects are equivalent while `equals` says they differ produces a set that silently
  holds one of them.
* **Inheritance and equality do not compose.** An `equals` written with `instanceof`
  accepts a subclass and is then asymmetric; one written with `getClass()` is symmetric
  and rejects every subclass. There is no third option, which is one of the reasons
  `[R:design-for-inheritance-or-forbid-it]` prefers `final`.

Failure-mode check, before a type is used as a key or put in a set: **which fields does
its equality read, and can any of them change while it is in there?**

This is `[R:make-illegal-states-unrepresentable]` where the language will not help: Java
cannot stop you writing an inconsistent contract, so the remedy is to generate it
(`record`) rather than to write it carefully.

## Catch what you can answer; never catch Exception [R:exceptions-name-what-failed]

> Partly held by lint:CauseDropped + lint:CatchesEverything + lint:ThrowsEverything where the controls pack is installed; whether a custom exception type tells its caller which failure happened is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits netty 7ba7da0f0; caffeine 9aee1dfb, 0aab7718; kafka 1fd9dd5805 -- read 2026-12-23, for what was added that day.

A `catch` clause is a claim that you can do something about what you caught. Catch the
type you can answer and let the rest go up.

`catch (Exception e)` claims you can answer everything, which is never true: it absorbs
the `IllegalStateException` from a bug three frames down and the
`InterruptedException` that was asking the thread to stop, and it treats both the same as
the `IOException` the author was thinking about. The narrower the caught type, the more
the code says. Multi-catch (`catch (IOException | TimeoutException e)`) is how you handle
two without widening to their common supertype.

Three refusals that carry most of the value:

* **Never swallow.** An empty catch block, or one that logs and continues, converts a
  failure into a wrong answer computed quickly. If there is genuinely nothing to do,
  rethrow; if the method cannot throw, that is the design problem to fix rather than to
  hide.
* **Never lose the cause.** `throw new ServiceException("failed")` discards the stack that
  says why. Wrapping is fine and often right — `throw new ServiceException("loading " + id, e)`
  — as long as the cause travels. A chain printed once at the edge is worth more than
  every layer restating what the layer beneath it already said.
* **Never catch `InterruptedException` without restoring the flag.** Either propagate it or
  `Thread.currentThread().interrupt()`; absorbing it silently is how a shutdown request
  disappears and a thread pool refuses to stop.

The interrupt flag is the one that experts still lose. In 2026 netty (7ba7da0f0), caffeine (9aee1dfb,
0aab7718) and kafka (1fd9dd5805) each repaired it: in a wait loop, around a user's callback, and in a
shutdown that stopped half-way. Restore the flag, and finish the cleanup first.

On checked exceptions, the choice is about the caller, not about taste: a condition the
caller can plausibly recover from is checked, and a programming error — a broken
precondition, an impossible state — is unchecked. The failure mode to avoid is declaring
`throws Exception`, which is checked in form and unanswerable in practice, and the one to
avoid next is making everything unchecked so the signature stops mentioning failure at
all. That is the Rust library's ban on erasing a typed error contract, arriving in a
language where the erasure is free and needs no crate. (Named in prose rather than by
tag: that rule has graduated to a hook, and citing a retired rule is a `lint` finding —
the same precedent `[R:doc-currency]` set.)

Exception types are types. One per condition a caller could treat differently, each
carrying the values that identify the instance — the id, the path, the elapsed time — so
one log line is enough to act on rather than the start of an investigation. A message
built by string concatenation with no fields is prose wearing a class name.

Failure-mode check, at every `catch`: **what will this clause do with a failure I have not
thought of?** If the answer is "the same thing", the caught type is too wide.

## Comparing boxed numbers with == works until the value exceeds 127 [R:identity-is-not-equality-for-boxes]

> Held by lint:ReferenceEquality where the controls pack is installed; elsewhere by this instruction alone.

> Written down from Corrected 2026-12-23 on JDK 25, from the comparisons named here.

`==` on a reference asks whether these are the same object. On a boxed number or a string
that is almost never the question, and the language will not stop you asking it.

What makes this a rule rather than a known gotcha is *where* it is wrong. `Integer` caches
boxes for −128 to 127, so `==` returns the right answer for every small value and the
wrong one above it:

```java
Integer a = 127, b = 127;   a == b   // true
Integer a = 128, b = 128;   a == b   // false
```

A unit test written with an id of `1` or a quantity of `10` passes forever. Production
arrives with an order id of 5000 and the comparison silently starts returning false — and
it returns false *correctly*, in the sense that the two really are different objects, so
there is nothing to find in a debugger except two values that look identical.

String literals behave the same way for the same reason: literals are interned, so `==`
works for them and fails for any string that was built, read from a socket, parsed, or
concatenated at run time.

So:

* **Use `equals`** — or `Objects.equals(a, b)`, which also handles a null on either side
  and is the right default at a boundary where either may be absent
  (`[R:null-is-not-a-value]`).
* **Keep both sides one type.** `Objects.equals(1L, 1)` is false: a `Long` never equals an `Integer`. It
  compiles without a word. Error Prone's `EqualsIncompatibleType` finds it.
* **Use primitives where the value cannot be absent.** `int` rather than `Integer` removes
  the question entirely, along with the allocation and the possible
  `NullPointerException` on unboxing. A boxed type in a field or a signature should be
  there because absence is meaningful, not by default.
* **Compare enums with `==`** — that one is correct, deliberate, and null-safe, which is
  part of why enums are the right shape for a closed set
  (`[R:seal-the-alternatives]`).
* **Never unbox in a comparison chain.** `Integer x = null; if (x == 1)` throws; the
  unboxing is invisible in the source.

Failure-mode check, at every `==` between two references: **is this asking about identity?**
If the answer is that it is asking whether the values are the same, it is the wrong
operator and it will pass the tests.

## A class that hands out its own mutable state has no invariant [R:no-reference-to-internals-escapes]

> Partly held by lint:EI_EXPOSE_REP + lint:EI_EXPOSE_REP2 + lint:MutableKey where the controls pack is installed; mutable elements inside an unmodifiable list is held by this instruction alone, and without the pack so is the whole rule.

`private` is about who may *name* the field, not about who may change what it points at.
A getter returning the field hands out the field.

```java
private final List<Leg> legs;

public List<Leg> legs() { return legs; }               // callers can add to your order
public List<Leg> legs() { return List.copyOf(legs); }  // they cannot
```

Same access modifier, same `final`, opposite guarantees. `final` on a reference field
freezes the reference and says nothing about the object at the end of it, which is the
distinction that makes this worth a rule: a class can be entirely `private final` and
entirely mutable from outside.

Copy on the way in as well as on the way out. A constructor that stores the caller's list
has given the caller a handle to its own state, so the object can be mutated after
construction by code that has nothing to do with it — and the defect surfaces far from
both. `List.copyOf`, `Map.copyOf` and `Set.copyOf` do the copy and return something
unmodifiable in one step; `Collections.unmodifiableList` wraps without copying, so the
original still works as a back door and the wrapper is a view rather than a defence
(`[R:a-view-is-not-a-copy]`).

Two Java-specific escapes that are easy to miss:

* **A record's components are shallow.** A record with a `List` component is not immutable;
  it has a final reference to a mutable list, and the generated accessor returns it. Copy in
  the compact constructor, or the record is a value type in name only.
* **`this` escaping during construction.** Registering a listener, starting a thread, or
  calling an overridable method from a constructor publishes a half-built object — the
  fields assigned after that point are not yet visible, and a subclass's override runs
  before its own fields are initialised. The object exists before it is finished; do not let
  anyone else learn about it until it is.

Failure-mode check, for every method returning a reference and every constructor taking
one: **can the caller change what this points at, and would the class survive it?**

`[R:private-fields-only]` is the same argument in Rust and the two are deliberately
separate: satisfying that one is nearly automatic there and is only the first half here.

## Never return null to mean absent [R:null-is-not-a-value]

> Partly held by lint:NullAway + lint:AddNullMarkedToPackageInfo where the controls pack is installed; null from a library without annotations, and @Nullable where an empty value would do is held by this instruction alone, and without the pack so is the whole rule.

A method that can return nothing says so in its type. `null` does not say it; it only
does it.

The contract is the whole problem. `Order find(String id)` and `Order get(String id)` have
the same signature, and one of them returns `null` on a miss while the other throws --
the caller cannot tell which without reading the body, so it either checks everywhere or
checks nowhere, and both are wrong. `Optional<Order>` states the answer in the type: the
caller cannot reach the value without deciding what absence means.

Three shapes, and the right answer differs:

* **A method that may legitimately find nothing** returns `Optional<T>`. Use it at the
  return position and nowhere else -- an `Optional` field costs a second allocation and a
  second dereference on every read, and an `Optional` parameter forces every caller to wrap,
  which is three states (`null`, `empty`, `present`) where the signature promised two.
* **A method returning a collection** returns an empty one, never `null`. `Collections.emptyList()`
  allocates nothing and removes the check entirely; a null collection makes the caller write
  a guard before a loop that would have run zero times by itself.
* **A method that cannot meaningfully continue** throws. Absence and failure are different
  answers and must not share a return value.

Accepting `null` is a separate decision from returning it. At an API boundary, reject it
loudly -- `Objects.requireNonNull(x, "x")` in the constructor -- so the failure lands at
the boundary that was handed the bad value rather than at the first dereference three
layers in. That is `[R:parse-dont-validate]` in a language whose type system will not
carry the witness: the check happens once, at the perimeter, and the field is trusted
afterwards because nothing else can write it (`[R:private-fields-only]`).

Where the codebase tolerates nullable references, annotate them and turn the analysis on.
`@Nullable`/`@NonNull` with a checker in the build is the difference between a convention
and a control; unenforced annotations are comments that look like types
(`[R:guarantee-needs-a-reader]`).

Failure-mode check, for any reference-returning method: **what does the caller do on a
miss, and what in the signature told them?** If the answer is a Javadoc line, nothing told
them.

This is `[R:no-sentinel-values]` in the language where the sentinel is built into every
reference type, which is why it needs its own rule rather than an instance of that one:
you cannot stop `null` existing, only stop it meaning something.

## An object handed to another thread is published safely, or it arrives half-built [R:publish-safely-or-not-at-all]

> Partly held by lint:GuardedBy + lint:DoubleCheckedLocking + pack-test:jcstress where the controls pack is installed; a shared field that nobody annotated or tested is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Corrected 2026-12-23 on JDK 25, from JLS 25 section 17.4.5; commits tomcat f8e17ffa5a, elasticsearch fe3228a99ab.

Handing a reference to another thread is not the same as handing it the object. Name the
edge that makes the fields visible, or the reader may see the reference before the
contents.

The failure is specific and not intuitive: a thread can observe a **non-null** reference to
an object whose final assembly it cannot yet see, because the writes that filled the fields
and the write that published the pointer are not ordered with respect to each other. The
reader gets a real object with zeros and nulls in it. Nothing throws at the moment of
publication; the NullPointerException happens later, in code that did check for null, on a
field that was definitely assigned.

The mechanisms that establish the edge, cheapest first:

* **`final` fields.** A field assigned in the constructor and never after is guaranteed
  visible to any thread that sees the reference, without synchronisation — provided `this`
  did not escape during construction, which is exactly what
  `[R:no-reference-to-internals-escapes]` forbids and is why the two rules are not
  separable in practice. An immutable object with all-final fields is safe to hand to
  anyone, and this is the reason to prefer one.
* **`volatile`**, for the mutable case: a write to a volatile field happens-before every
  subsequent read of it, which publishes everything written before it.
* **A lock**, an `AtomicReference`, a `ConcurrentHashMap`, or a `BlockingQueue` — each
  carries the edge as part of its contract. This is why handing an object through a proper
  queue is safe and handing it through a plain field is not.
* **Starting the thread.** Everything the starter wrote before `Thread.start()` is visible to the new
  thread, and everything the thread wrote is visible after `join()`. A task given to an executor sees what
  was written before the submit. A write *after* the start has no such edge.
* **`VarHandle`** where the ordering must be stated precisely rather than taken at
  `volatile`'s strength.

What does **not** establish it: a `synchronized` block the reader does not also enter, a
`HashMap` shared between threads, a plain field assigned "long before" a thread that is already
running reads it, and "it works every time we run it" — which is
`[R:verify-ordering-on-the-weakest-target]` arriving in Java, since x86 hides most of this
and aarch64 does not. Most, not all: with two plain fields, jcstress on x86 saw the flag
without the data 37,740 times in 104 million runs. Run jcstress, not a loop of your own.

Failure-mode check, for every object crossing a thread boundary: **what happens-before
edge makes its fields visible, and can I name it?** If the answer is that the reference is
assigned earlier than the reader looks, that is an argument about time, and the JMM makes no
promises about time.

## A closed set of alternatives is a sealed hierarchy, matched exhaustively [R:seal-the-alternatives]

> Partly held by compiler:compiler.err.not.exhaustive + lint:DefaultOverClosedSet + lint:MissingCasesInEnumSwitch where the controls pack is installed; a closed set of cases that nobody sealed is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Corrected 2026-12-23 on JDK 25, from the same switches compiled before and after a case was added.

When the set of cases is fixed, say so in the type and let the compiler find every place
that must decide.

```java
public sealed interface Order permits Limit, Market, Stop {}

// no default: adding a permitted type stops this compiling
String describe(Order o) {
    return switch (o) {
        case Limit l  -> "limit at " + l.price();
        case Market m -> "market for " + m.quantity();
        case Stop s   -> "stop at " + s.trigger();
    };
}
```

The value is entirely in what it refuses. An open interface can gain an implementation in
another module, so no switch over it can ever be complete and every one needs a `default`
— and a `default` is a decision taken in advance on behalf of a case that did not exist
yet, which is the definition of a decision nobody made. Sealing closes the set, and an
exhaustive `switch` over a sealed type is then checked: add a permitted subtype and every
incomplete switch **fails to compile**, which is the report you want and the one no test
gives you.

So the shape to reach for is a sealed interface whose permitted types are records: the
cases are closed, each carries exactly its own data, and none carries a field belonging to
another. The shape to stop writing is the one it replaces — a class with a `type` field
and eight nullable columns, seven of which are null for any given instance, where the
combinations that cannot occur are representable and guarded by convention.

Two disciplines follow:

* **Never write `default` over a sealed type**, and do not add one to silence a warning.
  It converts a compile error into a runtime branch, which is the whole guarantee,
  discarded for a line. Where a genuine catch-all is needed, name the remaining cases.
* **An `enum` is the degenerate case and gets the same treatment**, in a switch *expression*. A switch
  *statement* over an enum compiles with a case missing and does nothing for it, in the arrow form too.
  Use the expression, or add `case null`, which makes the compiler check the statement. Error Prone's
  `MissingCasesInEnumSwitch` finds the rest.
* **Recompile every user of the type.** A switch compiled before the new case was added throws
  `MatchException` at run time.

Failure-mode check, for any type with a set of alternatives: **what happens when somebody
adds a case tomorrow, and where does the compiler tell them what to update?** If nothing
tells them, the set was not closed.

`[R:make-illegal-states-unrepresentable]` is the general form and this is how Java spells
it; `[R:seal-closed-trait-sets]` is the same decision in Rust, where the mechanism is a
private supertrait rather than a `permits` clause.

## Implementing Serializable adds a constructor that checks nothing [R:serializable-is-a-second-constructor]

> Partly held by lint:SerializableClass + lint:BanSerializableRead where the controls pack is installed; an exception class with fields of its own is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Corrected 2026-12-23 on JDK 25, from the Java Object Serialization Specification on records.

`implements Serializable` is not a marker. It is a second, invisible, public constructor
that takes a byte array and performs no validation.

For a class, deserialization does not call your constructor. It allocates the object and writes the
fields directly from the stream, so every check the constructor makes — the non-null, the
range, the "these two fields must agree" — is skipped, and an attacker or a corrupted file
produces an instance the class's own author believes cannot exist. That is
`[R:private-fields-only]` and `[R:parse-dont-validate]` defeated by a language feature
rather than by anyone's code: the perimeter was built, and this walks around it.

**A record is the exception.** Its canonical constructor runs on every read, so a stream with
`lo` above `hi` fails with `InvalidObjectException`, where the same class read back happily with
its check never called. That closes the invariant hole and neither of the two below.

Two consequences beyond the invariant:

* **The field layout becomes a published API.** Once instances are serialized anywhere
  durable, renaming or removing a private field is a compatibility break. A `serialVersionUID`
  controls only whether the break is detected, not whether it happened.
* **Deserializing untrusted data is remote code execution**, not a theoretical risk. The
  stream chooses which classes to instantiate, and a gadget chain assembled from whatever
  is on the classpath does the rest. The JDK's own filtering
  (`ObjectInputFilter`) exists because the mechanism cannot be made safe by being careful
  with it.

So the default is: **do not implement it.** Where an object must cross a process boundary
or reach a disk, use an explicit format with an explicit parser — JSON, a schema, a binary
codec you wrote — so the reconstruction runs through a constructor and the perimeter
holds. The serialization format is then a decision with a version, rather than a shadow of
the class's private fields.

Where it cannot be avoided, make the type a record.
For a class, the obligations are real and none of them is optional: a
`readObject` that validates exactly what the constructor validates, `readResolve` for a
type that must be a singleton — an enum is `Serializable` correctly and for free, which is
one more reason to prefer one — and a declared `serialVersionUID` so the break is at least
visible. Treat every one of those as evidence that the type should not have been
serializable.

Failure-mode check, before adding the interface: **what does this class's constructor check,
and am I content for a byte stream to skip it?**

<!-- relearn:generated v0.8.1 sha256=45c03bbc4a59c079985d988342cbbd26dc84b95e1e9b5b67539e883f2cb5ffb1 rules=R:a-case-change-names-its-locale,R:a-map-function-leaves-the-map-alone,R:a-permit-is-given-back-once-on-every-path,R:a-repeating-task-catches-its-own-errors,R:a-speculated-path-deoptimises-when-the-input-changes,R:a-view-is-not-a-copy,R:a-wrapper-type-is-not-free-here,R:an-int-sum-wraps-without-a-word,R:an-interrupt-is-passed-on,R:close-what-you-open,R:design-for-inheritance-or-forbid-it,R:elapsed-time-is-a-nanotime-difference,R:equality-is-one-contract,R:exceptions-name-what-failed,R:identity-is-not-equality-for-boxes,R:no-reference-to-internals-escapes,R:null-is-not-a-value,R:publish-safely-or-not-at-all,R:seal-the-alternatives,R:serializable-is-a-second-constructor -- DO NOT EDIT; regenerate with `relearn build` -->
