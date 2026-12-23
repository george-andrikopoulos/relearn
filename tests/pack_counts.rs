//! The pack READMEs count their own contents, and this reads the counts.
//!
//! `copilot-pack/README.md` says *"52 rules, 746 lines"*; `claude-pack/README.md`
//! says *"27 rules"*, *"18 rules"*, and three more. Those numbers were written
//! by hand and **nothing checked them** — the federation programme names it as
//! the standing exposure, twice, and it is `[R:guarantee-needs-a-reader]` in the
//! repository whose own corpus carries that rule: a claim in prose with nothing
//! reading the state it asserts.
//!
//! **Each check owns its own denominator, and the two directions are separate:**
//!
//! * every **claim** resolves to a file in its pack and matches what that file
//!   actually contains, so a number cannot go stale while the tree moves;
//! * every **file** in a pack is the subject of at least one claim, so a sixth
//!   skill layer cannot arrive with the README silently unchanged — which is the
//!   drift that actually happens, and the direction a claims-only check misses.
//!
//! What this does **not** check is that the packs match the rules: `relearn
//! verify --targets copilot --out copilot-pack` holds that, and CI runs it as a
//! second output root. The two compose — README ↔ pack ↔ rules — and neither
//! needs to know how the other measures.
//!
//! Scope, stated because `[R:measure-the-claim-not-a-subset]` is what goes wrong
//! here: a **rule** is a `## ` heading ending in its `[R:tag]`, which is the form
//! every emitter writes and which no prose heading can accidentally match; a
//! **line** is `str::lines()`, which strips a trailing `\r`, so the count is the
//! same on a CRLF checkout as on an LF one (`[R:xplat-fixtures]`).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use relearn::fsio;
use relearn::rule::Home;

/// The packs that carry a hand-written inventory of themselves.
const PACKS: [&str; 2] = ["copilot-pack", "claude-pack"];

/// What a number in a README is counting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Unit {
    Rules,
    Lines,
}

impl Unit {
    fn label(self) -> &'static str {
        match self {
            Unit::Rules => "rules",
            Unit::Lines => "lines",
        }
    }

    /// What the file actually holds.
    fn measure(self, text: &str) -> usize {
        match self {
            // The form every emitter writes: `## Title [R:tag]`. Matching the
            // tag rather than the bare `## ` means a prose heading in a
            // hand-authored README section can never inflate a rule count.
            Unit::Rules => text
                .lines()
                .filter(|line| line.starts_with("## ") && ends_with_tag(line))
                .count(),
            // `lines()` strips a trailing `\r`, so a CRLF checkout counts the
            // same as an LF one.
            Unit::Lines => text.lines().count(),
        }
    }
}

/// One count a README claims about a file in its own pack.
#[derive(Debug)]
struct Claim {
    readme: PathBuf,
    source_line: usize,
    /// The path token as the README writes it, e.g. `global/SKILL.md`.
    token: String,
    unit: Unit,
    claimed: usize,
}

/// `## Something [R:some-tag]`, allowing for a trailing `\r` already stripped by
/// `lines()`.
fn ends_with_tag(line: &str) -> bool {
    let trimmed = line.trim_end();
    let Some(rest) = trimmed.strip_suffix(']') else {
        return false;
    };
    let Some((_, tag)) = rest.rsplit_once("[R:") else {
        return false;
    };
    !tag.is_empty()
        && tag
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// Every `<number> rules` / `<number> lines` phrase on a line.
fn counts_on(line: &str) -> Vec<(Unit, usize)> {
    let tokens: Vec<&str> = line.split_whitespace().collect();
    tokens
        .windows(2)
        .filter_map(|pair| {
            let n: usize = pair[0].parse().ok()?;
            // `rules,` and `lines —` both appear: keep the letters only.
            let word: String = pair[1].chars().filter(char::is_ascii_alphabetic).collect();
            match word.as_str() {
                "rules" | "rule" => Some((Unit::Rules, n)),
                "lines" | "line" => Some((Unit::Lines, n)),
                _ => None,
            }
        })
        .collect()
}

/// The first `*.md` path token on a line, if there is one.
fn file_token(line: &str) -> Option<&str> {
    line.split_whitespace().find(|t| t.ends_with(".md"))
}

/// Every claim a README makes: a line naming a `.md` file **and** a count.
fn claims_in(readme: &Path) -> Vec<Claim> {
    let text = fs::read_to_string(readme).expect("a readable README");
    text.lines()
        .enumerate()
        .filter_map(|(i, line)| {
            let token = file_token(line)?;
            let counts = counts_on(line);
            (!counts.is_empty()).then(|| {
                counts.into_iter().map(move |(unit, claimed)| Claim {
                    readme: readme.to_path_buf(),
                    source_line: i + 1,
                    token: token.to_owned(),
                    unit,
                    claimed,
                })
            })
        })
        .flatten()
        .collect()
}

/// Every `*.md` file under `dir`, recursively.
fn markdown_under(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(next) = stack.pop() {
        for entry in fs::read_dir(&next).expect("a readable pack directory") {
            let path = entry.expect("a readable entry").path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|e| e == "md") {
                out.push(path);
            }
        }
    }
    out.sort();
    out
}

/// The one file in `files` whose path ends with the README's token.
///
/// Resolved by **suffix match rather than by reading the ASCII tree**: the tree
/// drawing is decoration, and a check that parsed it would break on a redrawn
/// box character while the numbers it exists to guard stayed wrong. Ambiguity is
/// an error rather than a first match — two files ending in `SKILL.md` under one
/// token would mean the claim names neither.
fn resolve<'a>(token: &str, files: &'a [PathBuf]) -> Result<&'a PathBuf, String> {
    let token = token.replace('\\', "/");
    let matches: Vec<&PathBuf> = files
        .iter()
        .filter(|path| {
            let as_posix = path.to_string_lossy().replace('\\', "/");
            as_posix.ends_with(&format!("/{token}")) || as_posix == token
        })
        .collect();
    match matches.as_slice() {
        [one] => Ok(one),
        [] => Err(format!("no file in the pack is named {token}")),
        several => Err(format!("{} files match {token}", several.len())),
    }
}

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Every number a pack README states about its own contents is the number that
/// file actually holds.
#[test]
fn every_count_a_pack_readme_claims_is_the_one_its_file_holds() {
    let root = root();
    let mut checked = 0;

    for pack in PACKS {
        let dir = root.join(pack);
        let files = markdown_under(&dir);
        let readme = dir.join("README.md");
        let claims = claims_in(&readme);

        assert!(
            !claims.is_empty(),
            "{pack}/README.md states no counts at all — either the inventory was \
             removed, or this parser has stopped recognising it, and a check that \
             measures nothing passes"
        );

        for claim in claims {
            let path = resolve(&claim.token, &files).unwrap_or_else(|why| {
                panic!(
                    "{}:{} claims {} {} about {}, but {why}",
                    claim.readme.display(),
                    claim.source_line,
                    claim.claimed,
                    claim.unit.label(),
                    claim.token
                )
            });
            let text = fs::read_to_string(path).expect("a readable pack file");
            let actual = claim.unit.measure(&text);
            assert_eq!(
                actual,
                claim.claimed,
                "{}:{} says {} has {} {}, and it has {actual}. \
                 The number is hand-written; the file is generated — fix the README",
                claim.readme.display(),
                claim.source_line,
                claim.token,
                claim.claimed,
                claim.unit.label(),
            );
            checked += 1;
        }
    }

    // Six claims exist today: the copilot file's rules and lines, and one rule
    // count per skill layer. The floor is deliberately below that — it asserts
    // the parser found a real inventory rather than pinning a number that would
    // have to be edited every time a layer is added, which is the maintenance
    // burden that makes a check get deleted.
    assert!(
        checked >= 5,
        "only {checked} claim(s) checked across {} pack(s) — too few to mean anything",
        PACKS.len()
    );
}

/// **The other direction, and the one that catches what actually drifts.** A
/// sixth home layer arrives, `relearn build --out claude-pack` writes its
/// `SKILL.md`, `verify` is green because the pack matches the rules — and the
/// README still lists five. Every claim would still be correct; the inventory
/// would be a lie by omission.
#[test]
fn every_file_in_a_pack_is_counted_by_its_readme() {
    let root = root();

    for pack in PACKS {
        let dir = root.join(pack);
        let readme = dir.join("README.md");
        let claimed: Vec<String> = claims_in(&readme)
            .into_iter()
            .map(|claim| claim.token)
            .collect();

        for path in markdown_under(&dir) {
            if path == readme {
                continue; // the README does not count itself
            }
            let as_posix = path.to_string_lossy().replace('\\', "/");
            assert!(
                claimed
                    .iter()
                    .any(|token| as_posix.ends_with(&format!("/{token}"))),
                "{} is in {pack} and {}/README.md counts nothing about it — the \
                 inventory is missing a line",
                path.display(),
                pack
            );
        }
    }
}

/// How many rules each home holds, by the name the README's table gives it:
/// every project home counts as `project-*`.
fn rules_by_layer() -> BTreeMap<String, usize> {
    let library = fsio::load_rules(&root().join("rules"))
        .expect("the corpus loads")
        .validate()
        .expect("the corpus validates");
    let mut layers = BTreeMap::new();
    for rule in library.rules() {
        let layer = match rule.home() {
            Home::Global => "global".to_owned(),
            Home::Org { .. } => "org-*".to_owned(),
            Home::Domain { name } => format!("domain-{}", name.as_str()),
            Home::Project { .. } => "project-*".to_owned(),
        };
        *layers.entry(layer).or_insert(0) += 1;
    }
    layers
}

/// The per-layer table: `` | `<layer>` | <count> | … | `` rows.
fn layer_rows(text: &str) -> BTreeMap<String, usize> {
    text.lines()
        .filter_map(|line| {
            let mut cells = line.strip_prefix("| `")?.split('|');
            let layer = cells.next()?.trim().strip_suffix('`')?;
            Some((layer.to_owned(), cells.next()?.trim().parse().ok()?))
        })
        .collect()
}

/// **The table lists every layer once, with the count the rules give it.**
/// Compared as whole maps, so a missing layer, an extra one and a wrong count
/// all fail.
#[test]
fn the_copilot_readme_table_counts_every_layer() {
    let readme = fs::read_to_string(root().join("copilot-pack/README.md")).expect("the README");
    assert_eq!(
        layer_rows(&readme),
        rules_by_layer(),
        "left: what copilot-pack/README.md says; right: what rules/ holds"
    );
}

/// The layers a `### … set` section speaks for.
fn layers_of_section(heading: &str) -> Option<&'static [&'static str]> {
    Some(match heading.trim() {
        "### The Rust set" => &["domain-rust", "domain-rust-std"],
        "### The tokio, HTTP and unsafe Rust sets" => {
            &["domain-tokio", "domain-http-api", "domain-unsafe-rust"]
        }
        "### The Java set" => &["domain-java"],
        "### The Python set" => &["domain-python"],
        "### The PyO3 set" => &["domain-pyo3"],
        "### The TypeScript set" => &["domain-typescript"],
        "### The Go set" => &["domain-go", "domain-go-service"],
        "### The Rattle set" => &["domain-rattle"],
        "### The JavaScript set" => &["domain-javascript"],
        "### The shell set" => &["domain-shell"],
        "### The SQL set" => &["domain-sql"],
        "### The HTML and CSS set" => &["domain-html"],
        "### The IAM set" => &["domain-iam"],
        "### The low-latency set" => &["domain-low-latency"],
        _ => return None,
    })
}

/// `All <N> … are included`, as the number and the heading above it.
fn all_included(text: &str) -> Vec<(String, usize)> {
    let mut heading = "";
    let mut found = Vec::new();
    for line in text.lines() {
        if line.starts_with('#') {
            heading = line;
        }
        let count = line
            .strip_prefix("All ")
            .and_then(|rest| rest.split_whitespace().next())
            .and_then(|n| n.parse().ok());
        if let Some(n) = count {
            found.push((heading.to_owned(), n));
        }
    }
    found
}

/// **Every "All N are included" is the size of the layers it speaks for.** A
/// section this test does not know fails, so a new language's line cannot arrive
/// uncounted.
#[test]
fn every_all_included_line_counts_its_layers() {
    let readme = fs::read_to_string(root().join("copilot-pack/README.md")).expect("the README");
    let layers = rules_by_layer();
    let claims = all_included(&readme);
    assert!(
        !claims.is_empty(),
        "no \"All N are included\" line was found"
    );
    for (heading, claimed) in claims {
        let homes = layers_of_section(&heading)
            .unwrap_or_else(|| panic!("no layer is named here for \"{heading}\": add it"));
        let held: usize = homes.iter().map(|h| layers.get(*h).unwrap_or(&0)).sum();
        assert_eq!(
            claimed, held,
            "\"{heading}\" says {claimed}; {homes:?} hold {held}"
        );
    }
}

/// `hooks-pack/README.md` lists its scripts in a table — `| \`<name>.sh\` |
/// \`[R:tag]\` | …` — and that table is checked both ways, as the counts above
/// are: every row names a script in the pack and the rule it was generated
/// for, and every detector script in the pack has a row. The runner is named
/// in the README's prose rather than the table, because it is not a detector.
#[test]
fn the_hooks_pack_readme_lists_every_detector_script_and_its_rule() {
    let dir = root().join("hooks-pack");
    let readme = fs::read_to_string(dir.join("README.md")).expect("a readable README");
    let rows: Vec<(String, String)> = readme
        .lines()
        .filter_map(|line| {
            let cells: Vec<&str> = line.split('|').map(str::trim).collect();
            let script = cells.get(1)?.strip_prefix('`')?.strip_suffix(".sh`")?;
            let tag = cells.get(2)?.strip_prefix("`[")?.strip_suffix("]`")?;
            Some((format!("{script}.sh"), tag.to_owned()))
        })
        .collect();

    let mut scripts: Vec<String> = fs::read_dir(dir.join("hooks"))
        .expect("the pack's hooks directory")
        .map(|entry| {
            entry
                .expect("a readable entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .filter(|name| name.ends_with(".sh") && name != "test-detectors.sh")
        .collect();
    scripts.sort();
    let mut listed: Vec<String> = rows.iter().map(|(script, _)| script.clone()).collect(); // allow:clone: the sorted list is compared, the rows are read again below
    listed.sort();
    assert!(!scripts.is_empty(), "the pack holds no detector script");
    assert_eq!(
        listed, scripts,
        "hooks-pack/README.md's table and the scripts in hooks-pack/hooks/ disagree"
    );

    for (script, tag) in rows {
        let text = fs::read_to_string(dir.join("hooks").join(&script)).expect("a listed script");
        assert!(
            text.lines().any(|line| line == format!("tag='{tag}'")),
            "hooks-pack/README.md says {script} holds [{tag}], and the script was generated for another rule"
        );
    }
}

/// The table's `Install` cell says whether a person following the README copies
/// the script, and nothing but this test reads it. `yes` exactly when the rule's
/// status names the hook, as `graduated` or `partial` does; `draft` otherwise,
/// which is a detector whose rule is still `active`, awaiting the graduation
/// review a passing fixture cannot stand in for. A draft marked `yes` would be
/// installed on every machine that follows the steps, unreviewed.
#[test]
fn the_hooks_pack_readme_marks_a_detector_installable_only_once_its_rule_names_it() {
    let readme =
        fs::read_to_string(root().join("hooks-pack/README.md")).expect("a readable README");
    let install: Vec<(String, String)> = readme
        .lines()
        .filter_map(|line| {
            let cells: Vec<&str> = line.split('|').map(str::trim).collect();
            let script = cells.get(1)?.strip_prefix('`')?.strip_suffix(".sh`")?;
            Some((script.to_owned(), (*cells.get(5)?).to_owned()))
        })
        .collect();
    assert!(
        !install.is_empty(),
        "hooks-pack/README.md has no Install column"
    );

    let library = relearn::fsio::load_rules(&root().join("rules"))
        .expect("the corpus loads")
        .validate()
        .expect("the corpus validates");
    for rule in library.rules() {
        let named: Vec<&str> = rule
            .status()
            .named_controls()
            .map(|controls| {
                controls
                    .as_slice()
                    .iter()
                    .filter(|c| c.kind() == relearn::rule::ControlKind::Hook)
                    .map(|c| c.name())
                    .collect()
            })
            .unwrap_or_default();
        // A commit-only detector has no hook script; repo-pack's README lists it.
        for detector in rule.detectors().iter().filter(|d| d.has_hook_script()) {
            let name = detector.name().as_str();
            let expected = if named.contains(&name) {
                "yes"
            } else {
                "draft"
            };
            let cell = install
                .iter()
                .find(|(script, _)| script == name)
                .map(|(_, cell)| cell.as_str());
            assert_eq!(
                cell,
                Some(expected),
                "hooks-pack/README.md's Install cell for {name}.sh must read {expected}: [{}] {} it",
                rule.tag().as_str(),
                if expected == "yes" {
                    "names"
                } else {
                    "does not name"
                }
            );
        }
    }
}

// --- the paste-in prompts ----------------------------------------------------
//
// Each pack README carries a prompt to paste into an assistant, and the prompt
// states the line counts the person should expect back. Those figures are the
// one check a person can make without reading the file, so a stale one teaches
// them to ignore the check. Until 2026-11-02 nothing read them: every one was
// found stale on the day this was written (copilot 2464 against 2500, `global`
// alone 633 against 669, claude-pack's `global` 638 against 674), and the
// claude-pack prompt named five skills of ten.

/// The figures `copilot-pack/README.md` states: `(expected: N)` and `N for this
/// pack` about the pack's own file, and `N for \`<home>\` alone` about a build
/// narrowed to one home.
#[derive(Debug, PartialEq, Eq)]
enum CopilotFigure {
    Pack(usize),
    Home(String, usize),
}

/// The last whitespace-delimited token of `before`, as a number.
fn trailing_number(before: &str) -> Option<usize> {
    before
        .split_whitespace()
        .next_back()?
        .trim_matches(|c: char| !c.is_ascii_digit())
        .parse()
        .ok()
}

fn copilot_figures(text: &str) -> Vec<(usize, CopilotFigure)> {
    let mut found = Vec::new();
    for (at, line) in text.lines().enumerate() {
        let n = at + 1;
        if let Some((_, after)) = line.split_once("(expected: ") {
            let digits: String = after.chars().take_while(char::is_ascii_digit).collect();
            if let Ok(v) = digits.parse() {
                found.push((n, CopilotFigure::Pack(v)));
            }
        }
        if let Some((before, _)) = line.split_once(" for this pack")
            && let Some(v) = trailing_number(before)
        {
            found.push((n, CopilotFigure::Pack(v)));
        }
        let segments: Vec<&str> = line.split(" for `").collect();
        for pair in segments.windows(2) {
            let Some((home, rest)) = pair[1].split_once('`') else {
                continue;
            };
            if rest.starts_with(" alone")
                && let Some(v) = trailing_number(pair[0])
            {
                found.push((n, CopilotFigure::Home(home.to_owned(), v)));
            }
        }
    }
    found
}

/// The lines a real copilot build of one home writes, through the binary.
fn copilot_lines_for_home(home: &str) -> usize {
    let scratch = tempfile::tempdir().expect("a scratch directory");
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_relearn"))
        .args(["build", "--targets", "copilot", "--home", home, "--out"])
        .arg(scratch.path())
        .arg("--rules")
        .arg(root().join("rules"))
        .output()
        .expect("run the relearn binary");
    assert!(
        output.status.success(),
        "a copilot build of `{home}` alone failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let text = fs::read_to_string(scratch.path().join(".github/copilot-instructions.md"))
        .expect("the single-home build writes the instruction file");
    Unit::Lines.measure(&text)
}

#[test]
fn every_line_count_the_copilot_prompt_states_is_the_one_a_build_writes() {
    let readme = root().join("copilot-pack/README.md");
    let text = fs::read_to_string(&readme).expect("read copilot-pack/README.md");
    let figures = copilot_figures(&text);
    assert!(
        figures
            .iter()
            .any(|(_, f)| matches!(f, CopilotFigure::Pack(_)))
            && figures
                .iter()
                .any(|(_, f)| matches!(f, CopilotFigure::Home(..))),
        "copilot-pack/README.md states no prompt figure of one kind or the other — \
         the prompt changed shape, or this parser stopped recognising it: {figures:?}"
    );
    let pack = fs::read_to_string(root().join("copilot-pack/.github/copilot-instructions.md"))
        .expect("read the pack's instruction file");
    let pack_lines = Unit::Lines.measure(&pack);
    for (line, figure) in figures {
        let (what, actual, claimed) = match figure {
            CopilotFigure::Pack(v) => ("this pack".to_owned(), pack_lines, v),
            CopilotFigure::Home(home, v) => {
                let actual = copilot_lines_for_home(&home);
                (format!("a build of `{home}` alone"), actual, v)
            }
        };
        assert_eq!(
            claimed, actual,
            "copilot-pack/README.md:{line} tells the person pasting the prompt to expect \
             {claimed} lines for {what}, and it has {actual}. Fix the README."
        );
    }
}

/// `Expected line counts: <skill> N, <skill> N, …` in `claude-pack/README.md`,
/// which may wrap across lines and ends at the first full stop.
fn claude_expected(text: &str) -> Option<(usize, Vec<(String, usize)>)> {
    let lines: Vec<&str> = text.lines().collect();
    let at = lines
        .iter()
        .position(|l| l.contains("Expected line counts:"))?;
    let joined = lines[at..].join(" ");
    let (_, after) = joined.split_once("Expected line counts:")?;
    let (list, _) = after.split_once('.')?;
    let pairs = list
        .split(',')
        .filter_map(|item| {
            let (name, n) = item.trim().rsplit_once(' ')?;
            Some((name.trim().to_owned(), n.parse().ok()?))
        })
        .collect();
    Some((at + 1, pairs))
}

#[test]
fn the_claude_prompt_states_every_skill_and_each_line_count_it_states_is_true() {
    let readme = root().join("claude-pack/README.md");
    let text = fs::read_to_string(&readme).expect("read claude-pack/README.md");
    let (line, pairs) = claude_expected(&text)
        .expect("claude-pack/README.md has an `Expected line counts:` list ending in a full stop");
    let skills_dir = root().join("claude-pack/skills");
    let mut on_disk: Vec<String> = fs::read_dir(&skills_dir)
        .expect("read claude-pack/skills")
        .map(|e| {
            e.expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    on_disk.sort();
    let mut stated: Vec<String> = pairs.iter().map(|(name, _)| name.clone()).collect(); // allow:clone: the sorted list outlives the borrow of `pairs` it is checked against
    stated.sort();
    assert_eq!(
        stated, on_disk,
        "claude-pack/README.md:{line} states line counts for a different set of skills \
         than the pack holds"
    );
    for (name, claimed) in pairs {
        let text = fs::read_to_string(skills_dir.join(&name).join("SKILL.md"))
            .expect("a stated skill's SKILL.md");
        let actual = Unit::Lines.measure(&text);
        assert_eq!(
            claimed, actual,
            "claude-pack/README.md:{line} tells the person pasting the prompt to expect \
             {claimed} lines for {name}, and it has {actual}. Fix the README."
        );
    }
}

/// The two prompt parsers, pinned on the shapes the READMEs use.
#[test]
fn the_prompt_parsers_read_the_shapes_the_readmes_use() {
    let copilot = "STEP 4 — the line count (expected: 2500), and\n\
                   the file: 2500 for this pack. A single-home build is\n\
                   shorter — 669 for `global` alone, 227 for `domain-rust` alone — so\n";
    assert_eq!(
        copilot_figures(copilot)
            .into_iter()
            .map(|(_, f)| f)
            .collect::<Vec<_>>(),
        vec![
            CopilotFigure::Pack(2500),
            CopilotFigure::Pack(2500),
            CopilotFigure::Home("global".to_owned(), 669),
            CopilotFigure::Home("domain-rust".to_owned(), 227),
        ]
    );
    let claude = "file was modified. Expected line counts: global 674, domain-rust\r\n232, \
                  project-relearn 16.\r\nMore prose, with a 7. in it\r\n";
    let (line, pairs) = claude_expected(claude).expect("the list is found");
    assert_eq!(line, 1);
    assert_eq!(
        pairs,
        vec![
            ("global".to_owned(), 674),
            ("domain-rust".to_owned(), 232),
            ("project-relearn".to_owned(), 16),
        ]
    );
}
