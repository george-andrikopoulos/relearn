+++
tag = "R:a-method-passed-is-unbound"
title = "A method passed as a value loses its `this`: pass an arrow, or bind it"
error_class = "Passing an object's method as a callback -- `addEventListener(\"click\", this.handle)`, `promise.then(service.save)`, `emitter.on(\"done\", job.finish)` -- when JavaScript decides `this` at the call, not at the definition, so the method runs with `this` undefined or set to the caller's object, and fails with 'cannot read properties of undefined' or, worse, reads and writes properties on the wrong object"
home = { kind = "domain", name = "javascript" }
created = "2026-12-12"
origin = "codified"
status = { kind = "partial", by = "lint:@typescript-eslint/unbound-method + compiler:TS2683", uncovered = "a method seen through an interface that declares it as a property", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-12 with the rest of the TypeScript set. In the class-based languages this corpus also covers, a method reference keeps its receiver; in JavaScript it does not, and the type checker accepts the reference unless told otherwise, so the habit transfers and the binding does not."
+++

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
