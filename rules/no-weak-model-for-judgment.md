+++
tag = "R:no-weak-model-for-judgment"
title = "Never route judgment work to a weak model, and never embed a sub-tier local LLM"
error_class = "Wiring a meaningfully less capable model into a tool for work that needs judgment, because it is convenient or needs no API key, so the tool degrades wherever that model runs"
home = { kind = "global" }
created = "2026-08-22"
origin = "codified"
status = { kind = "partial", by = "hook:no-embedded-local-llm", uncovered = "routing judgment to a cheaper hosted tier, and local runtimes the pattern does not name", date = "2026-11-02" }
incident = "Codification-dated: folded into ~/.claude/skills/rust-typedd/SKILL.md on 2026-07-22 from a standalone memory (the skill's own revision note records the fold and the removal of the atticked copy), then ported here 2026-08-22. Distinct from R:measure-cost-per-task, which it cites: that rule governs how to choose between capable models by measured cost, whereas this one is a capability floor that holds even when the cheaper option is genuinely cheaper per task."
published_incident = "Codified rather than mined, and folded in from a standalone note. The practice: a task requiring judgement — reviewing a design, deciding whether two rules contradict, weighing an argument — is not the place to economise on capability, because the failure mode is a confident answer that is wrong in a way nobody checks. It is distinct from choosing a model by measured cost per completed task: that rule governs how to choose, this one governs where the choice must not be made on price at all."

[[detector]]
name = "no-embedded-local-llm"
engine = "line-regex"
pattern = '[Oo]llama|llama[-_.]cpp|(localhost|127\.0\.0\.1):11434'
allow = "allow:local-model"
files = ["**/*.rs", "**/*.py", "**/*.ts", "**/*.js", "**/*.go", "**/*.java", "**/Cargo.toml", "**/package.json", "**/pyproject.toml", "**/requirements*.txt", "**/go.mod"]
events = ["claude-code-pre-tool-use"]
action = "warn"
message = "This wires a local model runtime into the tool. If the work it does needs judgment, route it to the capable model the tool already reaches instead of embedding a sub-tier one. A tightly scoped mechanical pass is the exception: mark the line with the override token and say why."

[[detector.fixture]]
path = "Cargo.toml"
input = 'ollama-rs = "0.2"'
expect = "hit"

[[detector.fixture]]
path = "src/summarise.rs"
input = 'let client = Ollama::new("http://localhost", 11434);'
expect = "hit"

[[detector.fixture]]
path = "src/summarise.py"
input = 'resp = requests.post("http://localhost:11434/api/generate", json=body)'
expect = "hit"

[[detector.fixture]]
path = "Cargo.toml"
input = 'reqwest = { version = "0.12", default-features = false }'
expect = "clean"

[[detector.fixture]]
path = "src/summarise.rs"
input = 'let client = Ollama::new("http://localhost", 11434); // allow:local-model: tokeniser count only'
expect = "clean"

[[detector.fixture]]
path = "docs/models.md"
input = 'We considered Ollama and refused it.'
expect = "clean"
+++

Work that needs judgment goes to a capable model. A sub-tier local LLM embedded in a tool degrades
that tool everywhere it runs, and silently.

* **Route judgment work to the capable model the tool already reaches.** When a tool needs
  intelligence, delegate through the existing subscription. The MCP server is the abstraction
  boundary, and clients are peers.
* **Never embed a sub-tier local LLM as a convenient, API-key-free fallback**: a 7B or 13B model
  behind Ollama, llama.cpp or similar. A meaningfully dumber model degrades the tool it is wedged
  into. Its output looks like ordinary tool output, not like a downgrade.
* **Do not let the sums decide it.** The cost argument usually offered for the local model is the
  price-tier fallacy that `[R:measure-cost-per-task]` names. This rule is not an economic one, and it
  holds even when the sums come out in the local model's favour.
* **A mechanical, tool-restricted pass can use a local model, scoped tightly.** Such a pass is a
  different matter: the floor applies to work whose answer is a judgement. Mark the call with
  `allow:local-model` and the reason, so the rule's detector passes it.

Failure-mode check: **is the answer this model gives a judgement, and is it going to the capable model
the tool already reaches?**
