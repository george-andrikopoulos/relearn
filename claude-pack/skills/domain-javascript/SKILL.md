---
name: domain-javascript
description: "Engineering discipline for working in javascript. Covers: a binding is const and never var; a callback receives more than you named; a callback you were given can throw; a caught value is unknown; a date string says its zone; a delay is a minimum and has a ceiling; a dictionary is a map; a fetch resolves on an error status; a global regex keeps its place; a key press may belong to the input method; a listener is removed by its owner; a long task blocks every other; a method passed is unbound; a number is not an integer; a regex can take exponential time; a string is counted in code units; an array is walked with for of; an error event needs a listener; an import cycle reads a name too early; an install runs other peoples code; every promise is awaited or handled; json drops what it cannot say; nullish is not falsy; plain javascript can be type checked; readonly is a compile time promise; sort takes a comparator; state read before an await is stale after it; text never becomes html"
---

# domain: javascript rules

## Declare with const, use let to reassign, never var, and run everything in strict mode [R:a-binding-is-const-and-never-var]

> Partly held by lint:no-var + lint:prefer-const + lint:no-undef where the controls pack is installed; whether a script inside an HTML file is checked is held by this instruction alone, and without the pack so is the whole rule.

```js
for (var i = 0; i < 3; i++) later.push(() => i);   // 3, 3, 3: one variable
for (let i = 0; i < 3; i++) later.push(() => i);   // 0, 1, 2: a new one each time

function f() { totl = 5; }    // not strict: creates a global; strict: ReferenceError
```

* **`const` by default.** A reader then knows that the name never changes. It says nothing about the
  object behind it (`[R:readonly-is-a-compile-time-promise]`).
* **`let` where the name is really reassigned**, declared where it is first needed. Reading it before
  that line throws, where a `var` would give `undefined`.
* **Write modules.** An ES module and a class body are always strict. An old script or a CommonJS file
  is not, until `"use strict"` is its first statement. Set `"type": "module"` in `package.json`.
* **Do not start a value on the line after `return`.** The newline ends the statement, so
  `return` followed by an object on the next line returns `undefined`.
* **Let the linter hold it**: ESLint's `no-var`, `prefer-const`, `no-undef` and `no-unreachable`.

Failure-mode check, for a function made in a loop: **which variable does it see when it runs, and is
there one for each turn?**

## Pass an arrow that names its arguments, because the caller may send more than you expect [R:a-callback-receives-more-than-you-named]

> Partly held by lint:relearn/bare-callback + lint:max-params where the controls pack is installed; a wrapper typed `(...args: any[])` that passes on more than its caller sent is held by this instruction alone, and without the pack so is the whole rule.

JavaScript never checks how many arguments a call has. Extra ones are dropped, missing ones are
`undefined`, and neither is an error.

```js
["1", "2", "3"].map(parseInt)              // [1, NaN, NaN]: the index arrives as the radix
["1", "2", "3"].map((s) => parseInt(s, 10))
```

* **Write the arrow** when the function is not yours or has optional parameters. `map(String)` and
  `filter(Boolean)` are safe because each reads only its first argument.
* **An optional parameter added later is a breaking change** for each caller that passed the function
  by name. `map(formatPrice)` works until `formatPrice` takes a currency.
* **Take more than two parameters as one object**: `connect({ host, port, retry })`. A call then cannot
  swap two of them, and a missing one can be named in the error.
* **Refuse a missing required argument at the edge of a library**, where no type checker stands
  between you and the caller: `throw new TypeError("host is required")`.
* **A default applies only to `undefined`**, and not to `null` (`[R:nullish-is-not-falsy]`).

A method passed the same way loses its object as well (`[R:a-method-passed-is-unbound]`).

Failure-mode check, for each function passed by name: **what does the caller send as the second and
third argument, and what would mine do with them?**

## Finish your own bookkeeping before you call a function you were given, and catch what it throws [R:a-callback-you-were-given-can-throw]

> Partly held by lint:relearn/callback-last + pack-property:guarded-handler-never-throws where the controls pack is installed; a handler whose name the lint does not know, and your own steps in a caller further out is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits trpc 33ee2ba5, 296b6e47, 8ff8793e; socket.io 2403b880; undici ff68e0b7; hono 5e5b83d; and in Java resilience4j 2f3d998c -- read 2026-12-23.

A handler belongs to someone else. If it throws, the exception comes up through your code, and your
remaining lines do not run.

```js
// wrong: a throw in onMessage leaves the request pending for ever
onMessage(msg); pending.get(id)?.resolve(msg); pending.delete(id);

// right
pending.get(id)?.resolve(msg); pending.delete(id);
try { onMessage(msg); } catch (err) { reportError(err); }
```

* **Do your own steps first, call out last.** One step waits: say that a queue message is done only after its
  handler has succeeded, or a failure loses the message.
* **Do not swallow the error, and do not mistake it for your own.** socket.io caught it together with its
  decoder's errors, and dropped the connection. Report it: `reportError(err)` in a browser, or
  `queueMicrotask(() => { throw err; })` in Node, which has no `reportError`. That ends the process unless it
  has an `uncaughtException` handler, so a server passes the error to its logger.
* **An `async` handler fails later**, as a promise nobody holds. When it may be either, use
  `Promise.resolve().then(() => handler(msg)).catch(report)`.
* **Guard the handlers of errors too**: `onError`, an error formatter, a logger. In trpc a formatter that
  could not encode its result ended the server.
* **Call each handler once.** Clear the reference before the call, or keep a `done` flag.
* **One listener must not stop the next.** Catch inside the loop, not around it. In hono a throwing abort
  listener also skipped the built-in one that closes the stream.
* **Test with a handler that throws and one that rejects**, then send a normal message.

Failure-mode check, for each function you were given: **if it threw here, which of my lines would never
run?**

`[R:every-promise-is-awaited-or-handled]` covers your own promises. `[R:only-your-own-code-runs-under-a-lock]` is
the same distrust, for locks.

## A caught value is unknown: narrow it, chain the cause, and throw Errors that name what failed [R:a-caught-value-is-unknown]

> Partly held by lint:relearn/cause-kept + lint:@typescript-eslint/only-throw-error + compiler:TS18046 where the controls pack is installed; a cause lost in a helper that throws for you, and catching more than you can handle is held by this instruction alone, and without the pack so is the whole rule.

`throw` accepts any value, so a `catch` binding has no type the checker can promise. With
`useUnknownInCatchVariables` (part of `strict` since 4.4) it is `unknown`, which is the truth;
`catch (e: any)` puts the lie back.

```ts
try {
  await charge(order);
} catch (err) {
  if (err instanceof CardDeclined) return retryLater(order);
  throw new OrderFailed(order.id, { cause: err });   // keeps the original and its stack
}
```

* **Narrow before reading.** `instanceof` for your own classes, `err instanceof Error` before
  `.message`; anything else is reported as the unknown value it is (`String(err)`), not
  dereferenced.
* **Chain with `cause`** (ES2022): `new Error(message, { cause })`. Node and browser consoles
  print the chain; without it the original stack is gone and the log shows only the wrapper.
* **Throw `Error` subclasses that name the failure**, with the values as properties and `name`
  set, so a handler branches on the class and reads fields rather than matching a message
  (`[R:exceptions-name-what-failed]` in Java, `[R:errors-name-what-failed]` in Rust). Never
  throw a string: it has no stack.
* **Catch only what you can handle**, at the narrowest scope (`[R:catch-only-what-you-can-handle]`);
  a library `catch` that logs and continues reports every bug in its `try` as the failure it
  expected.
* **An expected failure can be a value.** Where the caller must handle it — a parse, a lookup —
  return `{ ok: true; value: T } | { ok: false; error: E }`, so the checker forces the handling
  (`[R:a-discriminated-union-ends-in-never]`), and keep exceptions for the unexpected.

`@typescript-eslint/only-throw-error` refuses throwing a non-Error, and
`use-unknown-in-catch-callback-variable` applies the same discipline to `.catch(...)` callbacks.

Failure-mode check, for every handler: **what can actually arrive in this binding, and what does
the handler do if it is not an Error?**

## A Date is an instant: parse only strings that state their offset, and do calendar arithmetic deliberately [R:a-date-string-says-its-zone]

> Partly held by lint:relearn/date-names-its-zone + pack-property:text-with-no-offset-is-refused where the controls pack is installed; the month that counts from 0, and a day taken as 24 hours is held by this instruction alone, and without the pack so is the whole rule.

A JavaScript `Date` is a count of milliseconds since the epoch — an instant, with no zone of its
own. Every method that formats or decomposes it applies UTC or the *machine's* local zone, and
the string parser chooses between them by the shape of the string:

```ts
new Date("2026-12-12")         // date-only ISO form: UTC midnight
new Date("2026-12-12T00:00")   // date-time with no offset: LOCAL midnight
new Date(2026, 11, 12)         // local; month 11 is December
```

Displayed in New York, the first is 11 December.

* **Strings that cross a boundary carry an offset**: ISO 8601 with `Z` or `+hh:mm`. Anything
  else goes through a function that decides its zone explicitly and refuses ambiguity
  (`[R:a-response-is-unknown-until-parsed]`); never hand an arbitrary string to `new Date()`,
  whose parsing of non-ISO forms is implementation-defined.
* **A calendar date is not an instant.** A birthday or a due date has no time and no zone; keep
  it as `"2026-12-12"` (a branded string, `[R:brand-a-domain-identifier]`) or a plain-date type,
  not as a `Date` at midnight somewhere.
* **Arithmetic in the right unit.** Durations in milliseconds; calendar steps — next month, the
  same time tomorrow — through a calendar-aware API: `Temporal` where the runtime provides it,
  otherwise a date library, because where daylight saving applies a day is not always
  86,400,000 ms.
* **Elapsed time uses `performance.now()`**, which is monotonic, not differences of
  `Date.now()`, which jumps when the clock is corrected.

`[R:a-datetime-carries-its-zone]` is the Python form.

Failure-mode check, for every date: **is this an instant or a calendar date, and in which zone
will this line interpret it?**

## A timer's delay is a minimum, and one over 24.8 days fires at once [R:a-delay-is-a-minimum-and-has-a-ceiling]

> Partly held by lint:no-restricted-globals + lint:no-restricted-imports + type:TS2345 where the controls pack is installed; time measured by counting ticks is held by this instruction alone, and without the pack so is the whole rule.

```js
setTimeout(renew, 30 * 24 * 60 * 60 * 1000);   // 30 days: over the limit, so it fires now
```

The delay is a signed 32-bit number of milliseconds, so the longest is 2,147,483,647, about 24.8 days.
Node prints a warning and uses 1. A monthly renewal then runs in a tight loop.

* **The same limit holds for `AbortSignal.timeout`** and for `setTimeout` from `node:timers/promises`. A
  request with a limit of 30 days is aborted at once.
* **Do not keep a long schedule in memory.** Store the due time, and look every few minutes for what is
  due. That also survives a restart, which a timer does not.
* **A delay is the earliest time, not the time.** The callback waits for whatever is running
  (`[R:a-long-task-blocks-every-other]`), and a browser slows the timers of a hidden tab to once a
  second or less.
* **Repeat async work with a loop, not `setInterval`**, which does not wait for a promise. The next run
  starts while the last is still going.

```js
while (!signal.aborted) { await poll(); await setTimeout(5_000, undefined, { signal }); }
```

Here `setTimeout` comes from `node:timers/promises`, and rejects when the signal aborts.
* **Measure elapsed time with `performance.now()`**, never by counting ticks
  (`[R:a-date-string-says-its-zone]`).
* **Call `unref()`** on a Node timer that should not keep the process alive.

Failure-mode check, for each timer: **can the delay pass 24 days, and what happens if the work outlasts
it?**

## Keyed data whose keys come from outside is a Map, never a plain object [R:a-dictionary-is-a-map]

> Partly held by lint:relearn/dictionary-is-a-map + lint:no-prototype-builtins + compiler:TS2532 where the controls pack is installed; a read `o[key]` that finds `constructor`, and a merge done by a package is held by this instruction alone, and without the pack so is the whole rule.

A plain object inherits from `Object.prototype`. Used as a dictionary, its key space already
holds `constructor`, `toString` and `hasOwnProperty`, and assigning to `obj["__proto__"]`
changes the object's prototype instead of storing a key.

```ts
const counts: Record<string, number> = {};
counts[word] = (counts[word] ?? 0) + 1;          // word "constructor": starts from a function

const counts = new Map<string, number>();
counts.set(word, (counts.get(word) ?? 0) + 1);   // any string is just a key
```

The serious form is **prototype pollution**: a deep merge or a path-setter given keys from
outside, such as `__proto__.isAdmin`, writes onto `Object.prototype`, and every object in the
process gains the property.

* **`Map` for keys you do not control**: every string is a key, iteration follows insertion
  order, `size` is exact, and `get` returns `T | undefined` honestly.
* **Where an object is required** — a JSON payload, say — create it with `Object.create(null)`,
  test membership with `Object.hasOwn`, and reject `__proto__`, `constructor` and `prototype` in
  any merge or path-set.
* **An index signature hides misses.** `Record<string, T>` claims every lookup returns `T`; with
  `noUncheckedIndexedAccess` it says `T | undefined`, which is the truth
  (`[R:a-bundler-strips-types-it-never-checks]`).
* **A `Record` over a closed key union** — `Record<"read" | "write", Handler>` — is fine and
  checked: those keys are yours.

Failure-mode check, for every object indexed by a value from outside: **what happens when the
key is `__proto__`?**

## fetch resolves on a 404 or a 500 and sets no deadline: check ok, and pass a timeout [R:a-fetch-resolves-on-an-error-status]

> Partly held by lint:no-restricted-globals + lint:no-restricted-imports + pack-test:lib/http.ts where the controls pack is installed; retries with no limit, and another HTTP library that resolves on an error status is held by this instruction alone, and without the pack so is the whole rule.

`fetch` rejects when there is no response: no network, a refused connection, an abort. Any response at
all is a success to it, a 500 included.

```js
const res = await fetch(url, { signal: AbortSignal.timeout(5_000) });
if (!res.ok) throw new HttpError(res.status, url);
const order = parseOrder(await res.json());
```

* **Check `res.ok` before the body**, in one wrapper that the whole codebase calls, so that no caller
  can forget it. An error page parsed as JSON fails later, with a message about `<`.
* **Always pass a time limit.** To combine it with the user's own cancel, use
  `AbortSignal.any([scope.signal, AbortSignal.timeout(ms)])`. The limit covers reading the body too.
* **Tell the failures apart**: `TimeoutError`, `AbortError` when the caller gave up, and `TypeError`
  for a network fault. The second is not an error to report.
* **Retry only what is safe to repeat**: a `GET`, or a request with an idempotency key. Wait longer
  each time, add some randomness, and set a limit.
* **A body can be read once.** Read it into a variable, or `clone()` the response first.
* **Then parse it** (`[R:a-response-is-unknown-until-parsed]`). A 200 says nothing about the shape.

Failure-mode check, for each request: **what does this code do with a 500, and with a server that
never answers?**

## A regular expression with the g or y flag remembers where it stopped, so never share one between calls to test or exec [R:a-global-regex-keeps-its-place]

> Partly held by lint:relearn/stateful-regex + lint:relearn/given-regex + lint:unicorn/no-unsafe-string-replacement where the controls pack is installed; a kept pattern that a package exports, and a replacement held in an object that another function applies is held by this instruction alone, and without the pack so is the whole rule.

A pattern with `g` or `y` is an object with state. `test` and `exec` start at its `lastIndex` and
move it after a match.

```js
const HAS_A = /a/g;
HAS_A.test("a");   // true
HAS_A.test("a");   // false: it started at index 1
HAS_A.test("a");   // true again
```

As a validator, it refuses every second valid input. A test that calls it once passes.

* **To ask whether a string matches, leave `g` off.** It has no use there.
* **To find every match, use `s.matchAll(re)`** or `s.replaceAll`. Both need the `g`, and neither leaves
  state behind. `matchAll` copies the pattern *with* its `lastIndex`, so it misses matches if a `test`
  had moved it. Give it a pattern of its own.
* **A loop over `exec` creates its pattern inside the function** that loops, and never leaves the
  loop early with a shared one.
* **In a replacement string, `$` is special**: `$&` is the match and `$1` a group. Where the
  replacement is data, pass a function: `s.replace(re, () => value)`.

Failure-mode check, for each pattern in a constant: **does it have `g` or `y`, and does any caller
use `test` or `exec`?**

## A key press can belong to the input method, so look at the composition before you act on it [R:a-key-press-may-belong-to-the-input-method]

> Partly held by lint:relearn/keys-through-own-key + pack-test:lib/own-key.ts where the controls pack is installed; a handler in a Vue or Svelte template, and an event name held in a variable is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits radix primitives ed3b0237; gitea ef529de0a, 58cd8244b; headlessui b98e642, dce2a1a; strapi b1e42fb746; material-ui 860fc72ef, c3d630917 -- read 2026-12-23.

A person who writes Japanese, Chinese or Korean types sounds, and presses Enter to pick the word. Your
`keydown` handler sees that Enter too.

```js
input.addEventListener("keydown", (e) => {
  if (e.isComposing || e.keyCode === 229) return;   // the input method's key, not ours
  if (e.key === "Enter") send();
});
```

In Edge 159 the Enter that picks a word arrives with `isComposing: true` and `keyCode: 229`. The next one,
which means "send", has `false` and `13`.

* **Return early while a composition is open**, before you look at the key. It holds for Enter, Escape,
  Tab and the arrows, which move in the list of words.
* **Check both properties.** Safari sends the key after the composition has ended, so `isComposing` is
  already false and only the 229 is left. The Radix commit records it.
* **In React, read `event.nativeEvent.isComposing`.** The event that React passes has no such field.
* **Put it in one function**, `isOwnKey(event)`, and use it in every handler on a text field: the search
  box, the tag input, the chat and the dialog that closes on Escape.
* **Prefer a `<form>` with a `submit` handler** to a handler for Enter. The browser then decides.
* **Test it**: dispatch a `KeyboardEvent` with `{ key: "Enter", isComposing: true }` and expect nothing.

Failure-mode check: **if this Enter picks a word in a Japanese keyboard, what does my handler do?**

What a native control already does for you is `[R:a-control-is-a-native-element]`.

## Whatever adds a listener, timer or subscription also removes it, through one AbortSignal [R:a-listener-is-removed-by-its-owner]

> Partly held by lint:relearn/listener-has-an-owner + compiler:TS2554 where the controls pack is installed; a Node `emitter.on` that nobody takes off, and a signal that nobody aborts is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits undici 313f4e01; got 3cc40b5, 602b179; react-router 19e1f0f2; trpc d10c84f7 -- read 2026-12-23, for what was added that day.

A listener is a reference from a long-lived object to your function, and from it to everything the
function uses. A component that listens on `window` and goes away without removing its listener is
still in memory, and still runs.

```js
target.addEventListener("x", () => save());
target.removeEventListener("x", () => save());   // removes nothing: this is another function

const scope = new AbortController();
window.addEventListener("resize", onResize, { signal: scope.signal });
socket.addEventListener("message", onMessage, { signal: scope.signal });
scope.abort();                                    // removes both
```

* **Give each owner one `AbortController`**, and pass its signal to every `addEventListener` and
  `fetch`. Ending the owner is then one call, and a new listener cannot be forgotten.
* **A short task on a long-lived signal removes its listener when it ends**, also when it succeeds. Each
  request otherwise leaves one on the signal of the whole program. undici, got, React Router and tRPC had
  this leak.
* **Node's `emitter.on` ignores a `{ signal }`** and says nothing. `events.on` and `events.once` take one.
* **Where there is no signal, keep the handle**: the same function for `removeEventListener`, the id
  for `clearInterval`, the observer for `disconnect()`.
* **Return the clean-up from the set-up**, as an effect in a UI framework does, so that the two are
  written together.
* **For one event, use `{ once: true }`.**
* **Read Node's `MaxListenersExceededWarning` as a leak**, until shown otherwise. Raising the limit
  hides it.
* **A cache keyed by an object is a `WeakMap`**, or it keeps each key alive.

Failure-mode check, for each `addEventListener`, `.on` and `setInterval`: **which line removes it, and
what makes that line run?**

## A long synchronous task stops every timer, request and click, so split it or move it to a worker [R:a-long-task-blocks-every-other]

> Partly held by lint:n/no-sync + lint:@typescript-eslint/require-await + pack-test:tools/loop-watch.ts where the controls pack is installed; how long a loop, a sort or a JSON.parse holds the thread, where no test runs it with the largest input is held by this instruction alone, and without the pack so is the whole rule.

One thread runs all of a program's JavaScript. While a function runs, nothing else does: no other
request is answered, no timer fires, no click is handled. A 10 ms timer set before a 300 ms loop
fires at about 300 ms.

* **`async` does not move work off the thread.** An `async` function runs synchronously up to its
  first `await`, and a loop with no `await` in it blocks exactly as before.
* **Awaiting a settled promise is not a pause.** Its continuation runs before timers and I/O, so a
  loop of `await null` still starves them. To let the rest run, yield to a task: `setImmediate` in
  Node, `scheduler.yield()` or `setTimeout` in a browser.
* **Keep `*Sync` calls to start-up and command-line scripts**, never in a handler. `readFileSync` and
  the synchronous crypto and compression calls hold every client for as long as they take.
* **Bound what one call may process.** `JSON.parse`, a sort or a regular expression over input of any
  size is a delay that the sender chooses. Limit the size first
  (`[R:a-regex-can-take-exponential-time]`).
* **Move real computation to a worker**: `worker_threads` in Node, a `Worker` in a browser. Passing
  the data copies it, unless its buffer is transferred, so measure that the move pays.
* **Measure the delay itself**: `monitorEventLoopDelay` from `node:perf_hooks`, or the long-task
  entries of `PerformanceObserver`. Average response time hides it.

`[R:a-coroutine-never-blocks-the-loop]` is the same rule in Python.

Failure-mode check, for each loop and `*Sync` call: **with the largest input allowed, how long does
everyone else wait?**

## A method passed as a value loses its `this`: pass an arrow, or bind it [R:a-method-passed-is-unbound]

> Partly held by lint:@typescript-eslint/unbound-method + compiler:TS2683 where the controls pack is installed; a method seen through an interface that declares it as a property is held by this instruction alone, and without the pack so is the whole rule.

In JavaScript `this` is decided by how a function is called. `obj.method()` passes `obj`;
`const f = obj.method; f()` passes `undefined` in strict-mode code, which every module and class
body is; and an event emitter passes itself. A method reference carries no memory of the object
it came from.

```ts
class Uploader {
  private count = 0;
  onDone() { this.count++; }
}
const u = new Uploader();
queue.on("done", u.onDone);           // this is the emitter: it increments the emitter's count
queue.on("done", () => u.onDone());   // this is u
```

* **Pass an arrow that calls the method**, or `u.onDone.bind(u)`. Where the listener must be
  removed later, keep the bound function: removal needs the same reference.
* **Methods meant to be passed around are arrow-function properties**
  (`onDone = () => { this.count++; };`): bound per instance, at the cost of one function per
  instance instead of one on the prototype.
* **Declare `this` where a function depends on it**: a `this: Uploader` parameter makes the
  checker refuse a call that would bind it wrongly.

`@typescript-eslint/unbound-method` reports a method reference passed where its `this` would be
lost.

Failure-mode check, for every method reference that is not called on the spot: **what will
`this` be when it runs?**

## A JavaScript number is a double: integers above 2^53 lose digits, and parsing a number is explicit [R:a-number-is-not-an-integer]

> Partly held by lint:relearn/text-to-number + lint:no-restricted-properties + type:TS2345 where the controls pack is installed; a database driver that answers a rounded number, and a sum that grows past 2^53 is held by this instruction alone, and without the pack so is the whole rule.

Every `number` is an IEEE 754 double. Integers are exact up to `Number.MAX_SAFE_INTEGER`
(2^53 − 1); above that, not every integer is representable and the value rounds silently.

```ts
JSON.parse('{"id": 9007199254740993}').id   // 9007199254740992: a different ID
```

* **64-bit integers from outside are strings or `bigint`.** Ask the API or driver for string
  IDs (most can emit them), keep identifiers as branded strings
  (`[R:brand-a-domain-identifier]`), and use `bigint` where arithmetic on large integers is
  genuine.
* **Where the sender will not change, read the digits.** The function you pass to `JSON.parse` gets the
  original text as `context.source`, and `JSON.rawJSON` writes it back. It works in Node 24:
  `JSON.parse(s, (k, v, c) => (k === "id" ? c.source : v))`. A plain `JSON.parse` has already rounded.
* **Money is never a `number`**: `[R:money-is-not-a-float]` holds here with no exception —
  integer minor units within the safe range, or a decimal library.
* **Strings become numbers through one function that refuses garbage.** `Number("")` and
  `Number(" ")` are `0`, `parseInt("12px")` is `12`, and `parseInt` without a radix guesses.
  Check `Number.isFinite` or `Number.isSafeInteger` on the result and refuse otherwise, or let
  the schema at the boundary do it (`[R:a-response-is-unknown-until-parsed]`).
* **NaN is not an error.** It is unequal to everything, itself included, and arithmetic on it
  yields `NaN` silently; test with `Number.isNaN`, never `=== NaN`.
* **Division and remainder are not integer operations**: `7 / 2` is `3.5`, and `%` keeps the
  sign of the dividend. Use `Math.trunc` or `Math.floor` deliberately.

Failure-mode check, for every numeric value: **can it exceed 2^53, and if it arrived as text,
what did the parse refuse?**

## A regular expression applied to outside input can take exponential time, so bound the input and keep the pattern simple [R:a-regex-can-take-exponential-time]

> Partly held by lint:redos/no-vulnerable + lint:relearn/pattern-from-text where the controls pack is installed; the length limit on outside text, and a pattern inside a package is held by this instruction alone, and without the pack so is the whole rule.

The engine backtracks: when a match fails, it tries every other way to divide the text. Where one
repetition sits inside another over the same characters, the number of ways doubles with each
character.

```js
/^(a+)+$/.test("a".repeat(28) + "!")   // 1.4 s on one machine, and each further "a" about doubles it
```

Nothing can interrupt it, and it holds the only thread (`[R:a-long-task-blocks-every-other]`), so one
request stops the server.

* **Limit the length first**, before the pattern runs, to what the field can really hold.
* **Avoid a repetition inside a repetition**, and neighbours that match the same characters:
  `(\w+\s?)*`, `(a|a)*`, `.*.*`. Write the pattern so that each character can be consumed in only one
  way.
* **Anchor it** with `^` and `$`. An unanchored pattern is tried again from every position.
* **Prefer a parser or plain string methods** for structured text: `new URL(s)`, `split`,
  `startsWith`. An address is checked by sending mail to it, not by a page of pattern.
* **Escape text that becomes part of a pattern** with `RegExp.escape(s)` where the runtime has it, as
  Node 24 does. Never accept a whole pattern from a user, unless a linear-time engine such as RE2
  runs it.
* **Lint the patterns, and let a check that gives up fail.** `redos/no-vulnerable` in ESLint passes a
  pattern when its own check fails or times out, unless `ignoreErrors` is `false`.
* **Test the near miss.** A pattern is fast on what it accepts. The slow case is a long input that
  fails at its last character.

Failure-mode check, for each pattern that meets outside text: **how long does it take on the longest
input allowed, when the last character is wrong?**

## length, slice and indexing count UTF-16 code units, not characters [R:a-string-is-counted-in-code-units]

> Partly held by lint:relearn/text-limit + lint:relearn/text-cut + lint:relearn/chunk-decoded-alone where the controls pack is installed; two spellings compared without normalize, and a limit or a cut written as a bare number is held by this instruction alone, and without the pack so is the whole rule.

| Text | `length` | Code points, `[...s].length` | Seen by a person |
|---|---|---|---|
| `é` as one character | 1 | 1 | 1 |
| `é` as `e` and an accent | 2 | 2 | 1 |
| 😀 | 2 | 1 | 1 |
| 👨‍👩‍👧 | 8 | 5 | 1 |

* **Cut text between segments**, with `Intl.Segmenter`. `"😀".slice(0, 1)` is half a character, which
  becomes `�` when it is encoded.
* **Say what a limit counts.** A database column may count bytes or code points. Measure bytes with
  `new TextEncoder().encode(s).length`, and use the same unit on both sides.
* **Normalise before comparing or storing a key**: `s.normalize("NFC")`. The two spellings of `é` are
  otherwise two names.
* **Compare for people with `Intl.Collator`**, and not with `toLowerCase()`, which depends on the
  language for some letters (`[R:sort-takes-a-comparator]`).
* **Decode a stream with one decoder**: `TextDecoder` with `{ stream: true }`, or
  `setEncoding("utf8")` in Node. Decoding each chunk alone breaks a character that spans two.

Failure-mode check, for each `length` and `slice` on text: **what does it do to 👨‍👩‍👧, and who else
counts the same limit?**

## Walk an array with for...of, never for...in, and never leave holes in one [R:an-array-is-walked-with-for-of]

> Partly held by lint:no-restricted-syntax + lint:@typescript-eslint/no-array-delete + lint:unicorn/no-new-array where the controls pack is installed; adding or removing while walking, and a hole made by writing past the end is held by this instruction alone, and without the pack so is the whole rule.

```js
for (const i in [7, 8]) i + 1;             // "01", "11": the keys are strings
new Array(3).map(() => 1);                 // three holes: the callback never ran
Array.from({ length: 3 }, () => 1);        // [1, 1, 1]
delete xs[1];                              // leaves a hole; the length is unchanged
```

* **`for (const x of xs)`** for the values, and `xs.entries()` where the index is needed too. It also
  works on a `Map`, a `Set`, a string and a generator, and it allows `await`, `break` and `return`.
* **`Object.entries(o)` for an object's own keys.** `for...in` also walks what it inherits.
* **Remove with `filter` or `toSpliced`**, and not with `delete`.
* **`new Array(n).fill([])` puts one array in every slot.** Use `Array.from` with a function when each
  needs its own.
* **Do not add or remove while walking.** `splice` inside the loop skips the next element. Build a new
  array instead.
* **An index out of range is not an error**: `xs[xs.length]` is `undefined`, and the fault shows up
  somewhere else. Use `xs.at(-1)` for the last one, and check for an empty array.

ESLint's `no-restricted-syntax` can refuse `ForInStatement`, and `no-sparse-arrays` refuses a hole in a
literal.

Failure-mode check, for each loop: **are these keys or values, and what happens with an empty array?**

## An error event with no listener is thrown and ends the process, and a try around pipe does not catch it [R:an-error-event-needs-a-listener]

> Partly held by lint:relearn/emitter-has-error-listener + pack-test:lib/owned.ts where the controls pack is installed; an emitter that is returned at once, or made by a function of a package is held by this instruction alone, and without the pack so is the whole rule.

Node's emitters report failure as an event. With nobody listening for `error`, the event is thrown, and
by then the `try` that started the work has ended.

```js
try { createReadStream(path).pipe(res); } catch { /* never runs for a missing file */ }

import { pipeline } from "node:stream/promises";
await pipeline(createReadStream(path), createGzip(), res);   // rejects, and closes all three
```

* **Join streams with `pipeline`**, never `.pipe()`. `.pipe()` passes data on and not errors, and it
  leaves the other streams open when one fails.
* **Give every long-lived emitter an `error` listener** where it is created: server, socket, database
  client, child process, worker.
* **A child process fails in two ways**: `error` when it could not start, and a non-zero code in
  `close` when it did. Handle both.
* **Do not carry on after `uncaughtException`.** Use it to log and exit, and let a supervisor restart
  the process, because its state is unknown.
* **Respect the pressure**: `write()` returning `false` asks you to wait for `drain`, and `pipeline`
  does it for you.

A rejected promise has the same fate (`[R:every-promise-is-awaited-or-handled]`).

Failure-mode check, for each emitter created: **if it fails one second from now, which line runs?**

## Modules that import each other see unfinished exports, so break the cycle [R:an-import-cycle-reads-a-name-too-early]

> Partly held by lint:import-x/no-cycle + lint:@typescript-eslint/no-require-imports where the controls pack is installed; work done when a module loads, and every cycle in a CommonJS project is held by this instruction alone, and without the pack so is the whole rule.

Modules run in order, once each. In a cycle, one of them must run before what it imports is ready.

| | A constant or class used at load time | A function declaration |
|---|---|---|
| ES modules | throws a `ReferenceError` | works, because it is hoisted |
| CommonJS | `undefined`, so `LIMIT + 1` is `NaN` | `undefined`, if not yet exported |

It works from one entry point and fails from another, so a passing test proves only its own order.

* **Move what both need into a third module** that imports neither. A cycle nearly always means that
  one file holds two things.
* **Import from the file that defines a name**, not from its own folder's `index.js`. Those index files
  are the usual source of cycles that nobody wrote.
* **Do nothing at load time but define.** Reading configuration, opening a connection or registering a
  handler goes into a function that `main` calls, and the order is then written down.
* **Check for cycles in the gate**: `import-x/no-cycle` in ESLint, or `madge --circular`. For `.ts` files
  the lint reports nothing until `import-x/extensions` lists `.ts`, and an import written as `./b` or
  `./b.js` needs a resolver too. Make a cycle on purpose and see it reported.
* **Read Node's warning** about a "non-existent property … inside circular dependency" as an error.

Failure-mode check, for each import: **does anything this file loads import this file again, and do I
use the name before both have finished?**

## An install runs other people's code, so install from the lockfile and choose which scripts may run [R:an-install-runs-other-peoples-code]

> Partly held by pack-test:.npmrc + pack-detector:ci-install + pack-detector:npx-fetches where the controls pack is installed; a package that acts when it is imported, and an install in a script that CI calls is held by this instruction alone, and without the pack so is the whole rule.

A dependency's install script runs as you, before you have used a line of it, and so does each of its
own dependencies.

* **CI and production run `npm ci`.** It installs exactly the lockfile and fails if `package.json`
  disagrees. Commit the lockfile, and read its diff: a one-line change can bring fifty packages.
* **Turn install scripts off** with `ignore-scripts=true` in the project's `.npmrc`, and rebuild by name
  the few that need theirs. It also stops your own `pre` and `post` scripts, so call those openly. npm 12
  blocks the scripts of dependencies by itself. npm 11 only warns, and with `strict-allow-scripts=true` it
  refuses. Both read the list `allowScripts` in `package.json`.
* **`npx NAME` fetches from the registry whatever has that name.** With TypeScript missing, `npx tsc`
  offers an old package called `tsc`, not the one you use. Install the tool as a dev dependency and use
  `npx --no-install`.
* **Check the name before adding it.** A package that an assistant suggests may not exist, or someone
  may have registered the name because assistants suggest it. Open its page and repository first.
* **Give the install step no secrets.** A publishing token or cloud key belongs only to the step that
  uses it (`[R:a-grant-is-derived-from-use]`).
* **Wait some days before taking a new release.** Most hijacked versions are found and removed quickly.
  `min-release-age=7` in `.npmrc` makes npm choose only versions that are at least seven days old.
* **Price it first** (`[R:price-every-dependency]`): the runtime already has `fetch`, `crypto.randomUUID`,
  `structuredClone`, a test runner and argument parsing.

Failure-mode check, for each line of the lockfile's diff: **who published this, and what did it run on
this machine?**

## Every promise is awaited, returned or explicitly handled, and an async callback is never given to code that ignores it [R:every-promise-is-awaited-or-handled]

> Partly held by lint:@typescript-eslint/no-floating-promises + lint:@typescript-eslint/no-misused-promises + lint:@typescript-eslint/return-await where the controls pack is installed; a promise kept in a variable and forgotten, and an async function set as `button.onclick` is held by this instruction alone, and without the pack so is the whole rule.

A promise nobody awaits is work nobody waits for and a failure nobody hears. Node terminates
the process on an unhandled rejection by default (since version 15); a browser logs it and
carries on. Neither is a decision the code made.

```ts
items.forEach(async (i) => { await save(i); });   // forEach ignores the promises: returns at once
await Promise.all(items.map((i) => save(i)));     // waits for all; the first rejection rejects

try { save(item); } catch { /* never runs: the rejection happens later */ }
```

* **`await` it, `return` it, or end it in a `.catch` that handles the error.** A deliberate
  fire-and-forget is written `void work().catch(report)`, so the decision and the error path
  are both on the page.
* **`forEach` and most event APIs ignore a returned promise.** Use `for … of` with `await` for
  sequential work, `Promise.all` over `map` for concurrent work, and `Promise.allSettled` when
  every outcome is wanted — its results are values to check, not exceptions.
* **A test awaits its assertion.** Since version 5, `fc.assert` of fast-check always returns a promise. A
  test of a false law that did not await it was shown as passed.
* **Bound the concurrency.** `Promise.all` over ten thousand items starts ten thousand requests
  at once; use a limiter (`[R:a-queue-without-a-bound-has-no-overload-behaviour]`).
* **Cancellation is passed, not implied**: an `AbortSignal` threaded through to `fetch` and
  timers, because a promise cannot be cancelled from outside.

The type-aware lints hold this exactly: `@typescript-eslint/no-floating-promises` (a promise
left unhandled in a statement) and `no-misused-promises` (a promise-returning function where a
void callback or a condition is expected). Turn both on, and fail the gate on them.

Failure-mode check, for every call that returns a promise: **who waits for this, and where does
its rejection go?**

## JSON.stringify silently drops or changes what JSON cannot hold, so convert on purpose [R:json-drops-what-it-cannot-say]

> Partly held by type:TS2322 + lint:no-restricted-properties + pack-property:what-was-sent-comes-back where the controls pack is installed; a logger or another library that calls `JSON.stringify` for you is held by this instruction alone, and without the pack so is the whole rule.

| Value | After `JSON.stringify` |
|---|---|
| `undefined` or a function, in an object | the key is gone |
| the same, in an array | `null` |
| `NaN`, `Infinity` | `null` |
| `Map`, `Set`, `Error` | `{}` |
| `Date` | a string, and it stays one after `JSON.parse` |
| `BigInt`, or a cycle | throws a `TypeError` |

Only the last row says that anything is wrong. An error logged as `{}` is the most common loss.

* **Convert at the edge, by name**: `[...map]`, `date.toISOString()`, `String(id)`. The other side
  parses it back (`[R:a-response-is-unknown-until-parsed]`).
* **Log an error by its fields**: `{ name, message, stack, cause }`, or a logger that knows errors.
* **Send `null` where absence has a meaning.** `{ email: undefined }` arrives as no key, which an
  update may read as "leave it".
* **Copy with `structuredClone`**, which keeps a `Date`, a `Map`, a `Set` and cycles, and throws on a
  function.
* **Never hash or compare JSON text** unless the keys are in a fixed order. Two equal objects can
  differ in it.

Failure-mode check, for each `JSON.stringify`: **what comes back from `JSON.parse`, for every type of
field in it?**

## Default with `??` and compare with `===`: falsy is not the same as absent [R:nullish-is-not-falsy]

> Partly held by lint:@typescript-eslint/prefer-nullish-coalescing + lint:@typescript-eslint/strict-boolean-expressions + lint:eqeqeq where the controls pack is installed; one absent value in the codebase, and a `?.` that hides a missing value is held by this instruction alone, and without the pack so is the whole rule.

`||` falls back on any falsy value: `0`, `NaN`, `""`, `false`, `null`, `undefined`. `??` falls
back only on `null` and `undefined`. The first is right when emptiness is the question, and
wrong for "was it supplied", which is the more common one.

```ts
const retries = opts.retries || 3;   // retries: 0 becomes 3
const retries = opts.retries ?? 3;   // 0 stays 0
```

* **Defaults use `??`, and `??=` to assign.** `@typescript-eslint/prefer-nullish-coalescing`
  finds the `||` that should be `??`.
* **Comparisons use `===` and `!==`** (`eqeqeq`). `==` applies abstract equality —
  `"" == 0`, `"0" == 0` and `[] == false` are all true — so the result depends on both
  operands' runtime types.
* **Conditions test what they mean**: `items.length === 0`, `name !== undefined`, `count > 0`,
  not `!items.length` or `if (name)`. `@typescript-eslint/strict-boolean-expressions` refuses a
  non-boolean condition and forces the explicit test.
* **One absent value per codebase.** Optional properties are `undefined`; `null` only where an
  external API returns it, converted at the boundary. Two representations of nothing means
  every check must test both (`[R:no-sentinel-values]`).
* **Optional chaining accepts absence at every step.** `a?.b?.c` yields `undefined` quietly
  when `a` is missing; where a missing `a` is a bug, that hides it. Use `?.` where absence is
  expected, not to quiet the checker.

`[R:truthiness-is-not-presence]` is the same hazard in Python.

Failure-mode check: **can this value legitimately be 0, "" or false — and if it is, which branch
runs?**

## Plain JavaScript can still be checked: turn on checkJs and write the types in JSDoc [R:plain-javascript-can-be-type-checked]

> Partly held by compiler:TS2551 + compiler:TS2345 + compiler:TS7006 where the controls pack is installed; whether the gate runs `tsc`, and a value that a package types as `any` is held by this instruction alone, and without the pack so is the whole rule.

```js
// @ts-check
/** @param {number} n */
export function twice(n) { return n * 2; }

twice("4");                                 // error: string is not assignable to number
const o = { retries: 1 };  o.retires = 2;   // error: property 'retires' does not exist
```

Without the first line, both run, and the second quietly adds a property.

* **Start with `// @ts-check`** in the files that matter most, then set `allowJs`, `checkJs` and
  `noEmit` in a `tsconfig.json` for the rest. The code that ships does not change.
* **Run it in the gate** as `tsc --noEmit`, not only in an editor
  (`[R:a-bundler-strips-types-it-never-checks]`).
* **Write types where values cross**: exported functions and what enters from outside. Inference does
  the rest.
* **Share a type** with `@typedef`, or import one: `/** @import { Order } from "./types.js" */`.
* **Lint as well.** ESLint's recommended set finds what types do not: a variable that nothing reads, a `case` that
  falls through, a condition that is always true.
* **For a new program of any size, propose TypeScript.** Choose JSDoc where a build step is not
  wanted: a script, a small library, a page with no bundler.

Failure-mode check: **if I misspell a property name now, which command fails?**

## `readonly` and `as const` are compile-time and shallow: share data immutably, and copy deliberately [R:readonly-is-a-compile-time-promise]

> Partly held by lint:relearn/shared-after-copy + lint:no-param-reassign + type:TS2540 where the controls pack is installed; a shallow copy that another function changes, and a second reference that is not read-only is held by this instruction alone, and without the pack so is the whole rule.

JavaScript passes objects by reference, and every cheap copy it makes is one level deep.
TypeScript's immutability markers are checks on one reference's view of a value — erased at
runtime, and shallow at compile time.

```ts
const config: Readonly<Config> = load();
config.limits.max = 99;          // compiles: Readonly is shallow
const next = { ...state };
next.items.push(item);           // mutates state.items as well
```

* **Do not mutate parameters.** Return a new value: `[...xs, x]`, `xs.toSorted()`,
  `xs.toSpliced()`, `{ ...o, field }`. The in-place methods — `sort`, `reverse`, `splice`,
  `push` — change the caller's array. Typing a parameter `readonly T[]` makes the checker
  refuse them.
* **Deep immutability is declared deeply**: a `DeepReadonly<T>` type, `as const` on literals
  (deep for the literal), and `Object.freeze` only where runtime enforcement is wanted —
  knowing `freeze` is shallow too.
* **An independent copy says how deep.** `structuredClone(x)` copies nested data, though not
  functions or class prototypes; a spread copies one level. For state updates, copy along the
  path that changes and share the rest.
* **`readonly` does not survive an alias.** A `readonly T[]` can be assigned from a `T[]` that
  someone else still mutates; the promise is about this reference, not the object.

`[R:a-copy-is-one-level-deep]` is the same discipline in Python.

Failure-mode check, for every object that crosses a function boundary: **if anything mutates a
nested value through either reference, who else sees it?**

## `sort` compares as strings unless given a comparator, and it reorders in place [R:sort-takes-a-comparator]

> Partly held by lint:@typescript-eslint/require-array-sort-compare + lint:unicorn/no-array-sort + compiler:TS2345 where the controls pack is installed; text for people sorted by code unit, and a comparator that contradicts itself is held by this instruction alone, and without the pack so is the whole rule.

The default comparator converts elements to strings and compares them by UTF-16 code units. For
plain ASCII strings that is roughly alphabetical; for everything else it is wrong in a way that
looks almost right.

```ts
[10, 9, 1].sort()                              // [1, 10, 9]
[10, 9, 1].toSorted((a, b) => a - b)           // [1, 9, 10]; the original is untouched
names.toSorted((a, b) => a.localeCompare(b))   // human order, locale-aware
```

* **Always pass a comparator.** Numbers: `(a, b) => a - b` (for finite numbers; compare bigints
  with `<`). Strings shown to people: `localeCompare` or a shared `Intl.Collator`. Dates: compare
  `getTime()`. Records: compare a key, and break ties explicitly so the order is total.
* **`toSorted` (ES2023) returns a new array**; `sort` reorders the one it was given, which the
  caller may still be using (`[R:readonly-is-a-compile-time-promise]`).
* **A comparator returns negative, zero or positive, consistently.** One returning a boolean,
  `(a, b) => a > b`, is not a comparator, and engines may produce any order from it.
* **Order by an explicit rank** where order carries meaning — severity, priority — never by the
  incidental string form of a value (`[R:order-by-explicit-rank]`).

`@typescript-eslint/require-array-sort-compare` refuses `sort()` and `toSorted()` without a
comparator.

Failure-mode check, for every sort: **what does this compare — and for numbers, negative values
or accented names, is that the order I meant?**

## What was read before an await may have changed after it, so read again, or make the change in one step [R:state-read-before-an-await-is-stale-after-it]

> Partly held by lint:relearn/shared-state-in-async + lint:require-atomic-updates + type:TS2322 where the controls pack is installed; a decision made before the await, a field written after it, and two processes is held by this instruction alone, and without the pack so is the whole rule.

One thread means that no other code runs *between* awaits. At each `await`, any other handler may run
to its own next one.

```js
async function pay(n) {
  const b = balance;        // both calls read 100
  await audit(n);
  balance = b - n;          // the last to finish wins: 50, not 20
}
```

* **Read, decide and write with no `await` between them.** `balance -= n` after the `await` is right.
  `balance = balance - await cost()` is not: the left operand is read before the wait. Nor is
  `balance -= await cost()`, for the same reason. ESLint's `require-atomic-updates` reports both.
* **Only the latest request may update the screen.** A search box that sends one request for each key
  shows whichever answer comes last. Abort the previous request, or compare a sequence number before
  using the answer.
* **Store the promise, not the result, when filling a cache.** Between the miss and the answer, every
  other caller also misses.

```js
let config;
const getConfig = () => (config ??= load().catch((e) => { config = undefined; throw e; }));
```

* **Put a lock where a sequence must not overlap**, a small promise queue for example. Keep it narrow.
* **Memory is not the only state.** Two server processes share a database and not a variable, so the
  check belongs in the write (`[R:a-read-then-write-is-one-transaction]`).

Failure-mode check, for each `await`: **which values read above it are used below it, and who could
have changed them?**

## Text enters a page through textContent, never through innerHTML [R:text-never-becomes-html]

> Partly held by lint:no-unsanitized/property + lint:no-unsanitized/method + lint:relearn/address-is-safe where the controls pack is installed; raw HTML in Vue and Svelte templates, and HTML joined on a server is held by this instruction alone, and without the pack so is the whole rule.

Markup parsed from a string cannot tell your tags from the user's. A script in a page acts as the
person who is signed in.

```js
row.innerHTML = `<td>${user.name}</td>`;   // the name <img src=x onerror=steal()> runs

const cell = document.createElement("td");
cell.textContent = user.name;               // always text
row.append(cell);
```

* **Use `textContent`, or the framework's ordinary interpolation**, which does the same.
* **Search for the ways around it**: `innerHTML`, `outerHTML`, `insertAdjacentHTML`,
  `dangerouslySetInnerHTML`, `v-html`, `{@html}`. Each use needs a reason beside it.
* **Where rich text is the feature, sanitise it** with a maintained library such as DOMPurify, at the
  point where it is inserted, and never with a regular expression.
* **An address is code too.** A `javascript:` link runs when clicked. Parse with `new URL` and allow
  only `https:`, `http:` and `mailto:`.
* **JSON inside a `<script>` element ends at `</script>`**, wherever it occurs in the data. Escape `<`
  as `\u003c`.
* **Add a Content Security Policy** that refuses inline script. It is the second barrier, for the use
  that was missed.
* **Better, let the browser refuse the string.** With the policy `require-trusted-types-for 'script'`,
  `innerHTML`, `insertAdjacentHTML` and `document.write` throw a `TypeError` when they are given text.
* **Check a message's sender.** A `message` handler compares `event.origin` with the one it expects
  before reading the data.

It is `[R:a-value-is-bound-never-spliced]` for a page instead of a query.

Failure-mode check, for each place that text reaches the page: **what happens if it is
`<img src=x onerror=alert(1)>`?**

<!-- relearn:generated v0.9.0 sha256=b74c0212165fb271d62e8aa5f710c43565415ec6698c151e9f3edac038aab369 rules=R:a-binding-is-const-and-never-var,R:a-callback-receives-more-than-you-named,R:a-callback-you-were-given-can-throw,R:a-caught-value-is-unknown,R:a-date-string-says-its-zone,R:a-delay-is-a-minimum-and-has-a-ceiling,R:a-dictionary-is-a-map,R:a-fetch-resolves-on-an-error-status,R:a-global-regex-keeps-its-place,R:a-key-press-may-belong-to-the-input-method,R:a-listener-is-removed-by-its-owner,R:a-long-task-blocks-every-other,R:a-method-passed-is-unbound,R:a-number-is-not-an-integer,R:a-regex-can-take-exponential-time,R:a-string-is-counted-in-code-units,R:an-array-is-walked-with-for-of,R:an-error-event-needs-a-listener,R:an-import-cycle-reads-a-name-too-early,R:an-install-runs-other-peoples-code,R:every-promise-is-awaited-or-handled,R:json-drops-what-it-cannot-say,R:nullish-is-not-falsy,R:plain-javascript-can-be-type-checked,R:readonly-is-a-compile-time-promise,R:sort-takes-a-comparator,R:state-read-before-an-await-is-stale-after-it,R:text-never-becomes-html -- DO NOT EDIT; regenerate with `relearn build` -->
