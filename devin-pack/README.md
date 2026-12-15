# devin-pack — the relearn loop as a Devin plugin

The error loop itself (fix the instance, name the class, decide rule or repair, home + enforcing
artefact + invocation, tag and record) packaged for Devin: cloud sessions, the Devin CLI and
Devin Desktop.

**Hand-authored, not generated.** Unlike `claude-pack/` and `copilot-pack/`, nothing here is an
emission of the rule library, and no gate checks it. It is a port of the relearn skill, so a
change to the loop must be made here by hand as well.

```
devin-pack/
├── .devin-plugin/plugin.json   manifest; the plugin name `relearn` is the slash-command namespace
├── AGENTS.md                   always-on rule: spots a correction and runs /relearn:capture;
│                               holds the citation format
├── rules/self-checks.md        triggered rule (trigger: model_decision): checks you write to
│                               validate a rule fail toward confirmation
└── skills/capture/SKILL.md     the six-step loop and the RELEARN block (triggers: user, model)
```

Only `AGENTS.md` is resident in every session; the loop loads when a correction happens.

## Install

Devin web app: **Customize → Plugins → Add plugin**, then either

- **From repository** — this repository, subdirectory `devin-pack`; or
- **Upload .zip** — zip the *contents* of this folder, so `.devin-plugin/` is at the top of the
  archive.

Pick the scope (Personal, Organization, Enterprise) from the menu in the page title.

Devin CLI: `devin plugins` installs from a git URL or a subfolder of a repo; run `devin plugins --help`
for the exact form, which this README does not restate.

## Try it

In a new session, correct Devin on something small and say "again". The turn should end with a
`RELEARN` block and a proposed home for the rule.
