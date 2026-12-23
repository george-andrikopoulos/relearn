+++
tag = "R:a-key-press-may-belong-to-the-input-method"
title = "A key press can belong to the input method, so look at the composition before you act on it"
error_class = "Acting on Enter or Escape in a text field without checking for composition, so that a person who writes Japanese, Chinese or Korean sends a half-written message when they pick a word"
home = { kind = "domain", name = "javascript" }
created = "2026-12-23"
origin = "codified"
source = "Commits radix primitives ed3b0237; gitea ef529de0a, 58cd8244b; headlessui b98e642, dce2a1a; strapi b1e42fb746; material-ui 860fc72ef, c3d630917 -- read 2026-12-23"
status = { kind = "partial", by = "lint:relearn/keys-through-own-key + pack-test:lib/own-key.ts", uncovered = "a handler in a Vue or Svelte template, and an event name held in a variable", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Five projects had fixed it. The rule was run in Edge 159 with a composition started through the DevTools protocol; Safari was read in the radix commit and not run."
+++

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
