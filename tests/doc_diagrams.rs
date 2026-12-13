//! The README's three diagrams restate the adoption guide as drawn text, and
//! until 2026-12-12 nothing read them (TODO: "if the guide changes its prompts,
//! the pictures go stale silently"). Each test pairs a label in an SVG with the
//! line of `docs/adopting-relearn.md` it restates, so a change to either side
//! fails here and names the pair to redraw. What is held: the new-project
//! steps (count, order and the guide heading each one draws), the five
//! documents, and the control ladder's order. Colours, layout and wording the
//! guide does not state are not held.

use std::fs;
use std::path::Path;

fn read(rel: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(rel);
    fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
        .replace("\r\n", "\n")
}

/// Every `<text>` and `<tspan>` run of an SVG, in document order, entities
/// decoded and whitespace trimmed; empty runs dropped.
fn drawn(name: &str) -> Vec<String> {
    let svg = read(&format!("docs/img/{name}.svg"));
    let mut out = Vec::new();
    let mut rest = svg.as_str();
    while let Some(open) = rest.find('<') {
        rest = &rest[open..];
        let Some(close) = rest.find('>') else { break };
        let tag = &rest[1..close];
        rest = &rest[close + 1..];
        let is_text = tag.starts_with("text") || tag.starts_with("tspan");
        if !is_text || tag.ends_with('/') {
            continue;
        }
        let end = rest.find('<').unwrap_or(rest.len());
        let run = rest[..end]
            .replace("&amp;", "&")
            .replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&#8250;", "›");
        let run = run.trim();
        if !run.is_empty() {
            out.push(run.to_owned());
        }
    }
    out
}

/// The text of a `## ` section of the guide, heading line excluded.
fn guide_section(title: &str) -> String {
    let guide = read("docs/adopting-relearn.md");
    let start = guide
        .find(&format!("\n## {title}\n"))
        .unwrap_or_else(|| panic!("the guide has no section `## {title}`"));
    let body = &guide[start + title.len() + 5..];
    let end = body.find("\n## ").unwrap_or(body.len());
    body[..end].to_owned()
}

/// Where each needle first appears in `runs`, in order; panics naming a
/// missing one.
fn positions(runs: &[String], needles: &[&str], picture: &str) -> Vec<usize> {
    needles
        .iter()
        .map(|n| {
            runs.iter().position(|r| r == n).unwrap_or_else(|| {
                panic!("{picture}.svg no longer draws {n:?}: redraw it, or update this pair")
            })
        })
        .collect()
}

fn ascending(xs: &[usize]) -> bool {
    xs.windows(2).all(|w| w[0] < w[1])
}

/// Each drawn step title, paired with the guide heading it restates.
const NEW_PROJECT_STEPS: [(&str, &str); 4] = [
    ("Describe it", "### 1. Describe it"),
    ("Chooses the rules", "### 2. The model chooses the rules"),
    ("Writes the plan", "### 3. Write the five documents"),
    ("The milestones", "### 4. Approve the milestones"),
];

#[test]
fn the_new_project_picture_draws_one_step_per_guide_prompt_in_order() {
    let section = guide_section("A new project: four prompts");
    let headings: Vec<&str> = section.lines().filter(|l| l.starts_with("### ")).collect();
    let paired: Vec<&str> = NEW_PROJECT_STEPS.iter().map(|(_, h)| *h).collect();
    assert_eq!(
        headings, paired,
        "the guide's new-project prompts changed: redraw docs/img/new-project.svg"
    );
    let runs = drawn("new-project");
    let titles: Vec<&str> = NEW_PROJECT_STEPS.iter().map(|(t, _)| *t).collect();
    assert!(
        ascending(&positions(&runs, &titles, "new-project")),
        "{runs:?}"
    );
    let numbers: Vec<String> = (1..=NEW_PROJECT_STEPS.len())
        .map(|n| n.to_string())
        .collect();
    let numbers: Vec<&str> = numbers.iter().map(String::as_str).collect();
    assert!(ascending(&positions(&runs, &numbers, "new-project")));
    let next = (NEW_PROJECT_STEPS.len() + 1).to_string();
    assert!(!runs.contains(&next), "a step the guide does not have");

    let readme = read("README.md");
    let alt = readme
        .lines()
        .find(|l| l.contains("docs/img/new-project.svg"))
        .expect("the README shows the new-project picture");
    for n in 1..=NEW_PROJECT_STEPS.len() {
        assert!(
            alt.contains(&format!("Step {n},")),
            "README alt text: {alt}"
        );
    }
    assert!(
        !alt.contains(&format!("Step {next},")),
        "README alt text: {alt}"
    );
}

#[test]
fn both_pictures_say_five_documents_as_the_guide_does() {
    assert!(
        guide_section("A new project: four prompts").contains("### 3. Write the five documents")
    );
    positions(&drawn("hero"), &["Five project documents"], "hero");
    positions(
        &drawn("new-project"),
        &["The five project files,"],
        "new-project",
    );
}

#[test]
fn the_ladder_climbs_in_the_reverse_of_the_guides_order_of_preference() {
    // Drawn bottom rung first; the guide lists the strongest control first.
    let runs = drawn("error-loop");
    let rungs = positions(
        &runs,
        &["Prose", "Hook or gate", "Test", "Type"],
        "error-loop",
    );
    assert!(ascending(&rungs), "{runs:?}");

    let guide = read("docs/adopting-relearn.md");
    let preference = guide
        .find("in this order of preference:")
        .expect("the guide states an order of preference for controls");
    let list = &guide[preference..];
    let at = |needle: &str| {
        list.find(needle)
            .unwrap_or_else(|| panic!("the guide's preference list no longer names {needle:?}"))
    };
    let order = [at("1. a type"), at("2. a test"), at("3. a gate")];
    assert!(
        ascending(&order),
        "the guide's order changed: redraw the ladder in docs/img/error-loop.svg"
    );
}
