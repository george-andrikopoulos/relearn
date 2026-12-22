+++
tag = "R:verify-the-glyph-exists"
title = "A character the UI draws must have a glyph in the faces the app actually loads"
error_class = "Choosing a character for a user interface from how it renders where it was written, not from the fonts the application loads, so it draws as an empty box"
home = { kind = "project", path = "design-architecture-tool" }
created = "2026-08-16"
origin = "mined"
status = { kind = "graduated", to = "test:client/src/app/font_tests.rs + gate:verify.sh emoji_ban", date = "2026-08-16" }
incident = "2026-08-16. CLAUDE.md's rule 1 -- the rule whose entire subject was preventing tofu boxes -- prescribed a fullwidth plus as the add symbol. That codepoint is a CJK width variant that none of the four faces egui 0.29 loads (Ubuntu-Light, Hack, NotoEmoji-Regular, emoji-icon-font) covers, so the NEW PROJECT and ADD SERVICE buttons drew as empty boxes for the entire life of the project. Two emoji had also slipped past the rule, in a window title and on a Topology button. The rule was violated three times while it was prose, and the third time the prose was the source of the defect."
+++

A character that renders in an editor, a terminal or a markdown preview proves nothing about the four
faces egui loads at runtime. The failure is silent: an empty box, not an error.

* **Ask the font stack, not the document.** `client/src/app/font_tests.rs` asks the real
  `FontDefinitions::default()`, the very stack the app builds, whether each non-ASCII character the UI
  draws has a glyph, in the proportional and monospace families both. What the table in CLAUDE.md claims
  is asserted against the thing it claims about.
* **Ban a whole uncovered block, not one codepoint.** `emoji_ban()` in `scripts/verify.sh` blocks
  astral emoji (U+1F000-U+1FAFF) and fullwidth forms (U+FF00-U+FFEF) in non-comment lines under
  `client/src`. Every member is equally uncovered, and banning one at a time is how the second one
  gets in.
* **Verify a substitute that an instruction file prescribes, like any other character.** This rule
  existed as prose, was read, and prescribed a codepoint that produced the exact defect it forbade. When
  the instruction itself is the defect, re-reading it does not help. Push the rule down a layer rather
  than restate it more firmly.

Failure-mode check, before any non-ASCII character reaches a widget: **which of the four loaded faces has
this glyph, and what asserted that?** If the answer is that it looked fine where it was typed, nothing has
been verified.
