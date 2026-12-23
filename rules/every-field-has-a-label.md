+++
tag = "R:every-field-has-a-label"
title = "Every input has a visible label tied to it, and an error that says what to do"
error_class = "Using a placeholder as the label, or placing label text near an input without connecting them, so that the hint is gone once typing starts, and a screen reader announces a field with no name"
home = { kind = "domain", name = "html" }
created = "2026-12-21"
origin = "codified"
status = { kind = "partial", by = "lint:relearn/field-label + lint:jsx-a11y/control-has-associated-label + pack-test:axe/label", uncovered = "whether the label's words are right, and an error message tied to no field", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the HTML and CSS set. In Edge 159 an input after an unconnected `<label>` had no label at all, although it looked right, and an input with no `name` was missing from the form's data."
+++

```html
<label for="email">Email</label>
<input id="email" name="email" type="email" autocomplete="email" required
       aria-describedby="email-error">
<p id="email-error">Enter an address such as name@example.com</p>
```

* **Connect them** with `for` and `id`, or put the input inside the label. A click on the text then puts
  the cursor in the field, which is a quick test.
* **A placeholder is an example**, not a label. It disappears when it is needed, and is usually too pale.
* **Give the field its `name`.** Without one it is not submitted, and nothing reports it.
* **Choose the type and `autocomplete`.** They decide the keyboard on a phone, the browser's own check and
  whether a password manager works. Never block pasting.
* **Put the error beside the field, in words that help**, connect it with `aria-describedby`, and set
  `aria-invalid="true"`. A red border says nothing to many people.
* **Keep what was typed** when the form comes back with an error.
* **Group radio buttons** in a `<fieldset>` with a `<legend>`, which asks the question.
* **The browser's check is a courtesy.** Anyone can send the request without it, so the server decides
  (`[R:a-request-is-parsed-before-the-handler]`).

Failure-mode check, for each input: **does a click on its label put the cursor in it?**
