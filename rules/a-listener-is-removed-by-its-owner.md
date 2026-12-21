+++
tag = "R:a-listener-is-removed-by-its-owner"
title = "Whatever adds a listener, timer or subscription also removes it, through one AbortSignal"
error_class = "Adding event listeners, intervals, observers or subscriptions with no matching removal -- or removing with a new function that is not the one added, which does nothing and says nothing -- so that handlers pile up, run several times for one event, and keep every object they refer to alive"
home = { kind = "domain", name = "javascript" }
created = "2026-12-21"
origin = "codified"
status = { kind = "active" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the JavaScript set. On Node 24, `removeEventListener` with an equal but separate function left the first one attached, and aborting a signal removed the two added with it."
+++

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
