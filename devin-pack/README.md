# devin-pack — the relearn loop as a Devin plugin

The error loop itself (fix the instance, name the class, decide rule or repair, home + enforcing
artefact + invocation, tag and record) packaged for Devin: cloud sessions, the Devin CLI and
Devin Desktop.

**Hand-authored, not generated.** Unlike `claude-pack/` and `copilot-pack/`, nothing here is an
emission of the rule library. It is a port of the relearn skill, so a change to the loop must be
made here by hand as well. `tests/devin_pack.rs` checks that the manifest lists what the pack
carries, and `scripts/devin-port-drift.sh` fails when the skill or the port has changed since the two
were last read side by side.

```
devin-pack/
├── .devin-plugin/plugin.json   manifest; the plugin name `relearn` is the slash-command namespace
│                               its `rules` list decides which rules load
├── AGENTS.md                   always-on rule: spots a correction and runs /relearn:capture;
│                               holds the citation format
├── rules/self-checks.md        triggered rule (trigger: model_decision): checks you write to
│                               validate a rule fail toward confirmation
└── skills/capture/SKILL.md     the six-step loop and the RELEARN block (triggers: user, model)
```

Only `AGENTS.md` is resident in every session; the loop loads when a correction happens. Devin
loads it because the manifest lists it. Version 1.0.0 did not, so there it never loaded: update.

## Install

Devin web app: **Customize → Plugins → Add plugin**, then either

- **From repository** — this repository, subdirectory `devin-pack`; or
- **Upload .zip** — zip the *contents* of this folder, so `.devin-plugin/` is at the top of the
  archive.

Pick the scope (Personal, Organization, Enterprise) from the menu in the page title.

Devin CLI:

```bash
devin plugins install george-andrikopoulos/relearn#devin-pack    # the correction loop
devin plugins install george-andrikopoulos/relearn#claude-pack   # the rules, as skills
devin plugins update                                             # both, at the latest commit
```

The second is the whole rule library, one skill for each language or subject, under the plugin
name `relearn-rules`. It is the same folder that Claude Code uses, and neither plugin needs the other.

These commands follow [Devin's plugin documentation](https://docs.devin.ai/cli/extensibility/plugins/overview.md)
as read on 2026-12-25. They have not been run here: this repository's machine has no Devin.

## Try it

In a new session, correct Devin on something small and say "again". The turn should end with a
`RELEARN` block and a proposed home for the rule.
