---
name: project-design-architecture-tool
description: "Engineering discipline for the design-architecture-tool repository. Covers: role is an edge property; seeded data needs a migration; verify the glyph exists"
---

# project: design-architecture-tool rules

## A role belongs to an edge endpoint, never to the thing at the end of it [R:role-is-an-edge-property]

> Also enforced by test:the_repository_derives_no_queue_role_from_a_spin_mode (documents) + test:spin_mode_does_not_change_a_single_queue_end_letter (renderers).

> Has recurred 2 time(s) since it was written; most recently 2026-08-30.

A service that writes into a queue is that queue's producer; one that reads from it is a consumer. Any
service is routinely both at once: a mid-chain hop consumes from its inbound queue and produces into
its outbound one. A role given to a whole service is correct only for a pure source or a pure sink, and
the diagram is wrong everywhere else.

* **Read a role from the direction of an edge**, never from a property of a service.
* **Read spin mode as a cost, not an identity.** It says how a service waits, and so how often an
  endpoint pays a socket crossing. It does not say what the service does with a queue. The cost is
  `SpinCost` and `HandoffSeverity` in `shared/src/model/handoff.rs`, and neither type can express a role,
  so neither can drift back into asserting one. Making the wrong statement unrepresentable is what ended
  this, after prose had failed three times.
* **When a correction is to a concept, search the whole repository for the claim** before calling it
  fixed. A derivation removed from the code lives on in the doc comments, and removed from those it
  lives on in the domain-knowledge section. Each fix here landed where the last reader complained,
  rather than everywhere the claim was made.
* **Pin the concept with a test, not the surface.**
  `spin_mode_does_not_change_a_single_queue_end_letter` would have failed on day one.

Failure-mode check: **if this service gained a second queue, in the other direction, would the role I
gave it still be true?**

## Seed data reaches only the installations that did not exist yet [R:seeded-data-needs-a-migration]

> Also enforced by test:the_catalogue_has_not_grown_without_a_migration_to_carry_it.

Adding a row to the built-in catalogue under `shared/src/model/ipc/catalog/` is **not** a code change on
its own. The code is correct, the suite is green, and the library in front of an existing user does not
change.

* **Add a version function in `server/src/db/migrations.rs` that calls `seed_builtin_library`, and
  bump `SCHEMA_VERSION`**, in the same change. Do this before touching the row count.
* **Test the upgrade, not only the outcome.** `test_db()` runs `migrate()` from v0, so a test database
  is always a fresh install and every test agrees with you.
  `v9_carries_the_chronicle_event_loop_row_into_an_existing_database` is the shape: open a database at
  the previous version, migrate it, and assert that the row arrived.
* **Seed on a version bump, never on every open.** Seeding on open would bring back every row a user
  deleted, on every restart, and deletion would stop meaning anything.
* **Respect a deletion in the migration.** `ipc_library_deleted` records them, and the seeder's insert
  carries `WHERE NOT EXISTS` against it. `restore-builtins` is the route that exists to undo one, and it
  clears the tombstones first.

Failure-mode check: **which databases does this change actually reach?** If the answer is "the ones
created after it ships", the migration is missing and the suite will not tell you.

`SEEDED_CATALOGUE_ROWS` fails the moment the row count moves without a version to carry it. That check
exists because the prose version of this rule did not hold.

## A character the UI draws must have a glyph in the faces the app actually loads [R:verify-the-glyph-exists]

> Also enforced by test:client/src/app/font_tests.rs + gate:verify.sh emoji_ban.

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

<!-- relearn:generated v0.1.0 sha256=766190b939c057524c7b8ed0fbd12491cb32049ea475aee6012a7a91616051cd rules=R:role-is-an-edge-property,R:seeded-data-needs-a-migration,R:verify-the-glyph-exists -- DO NOT EDIT; regenerate with `relearn build` -->
