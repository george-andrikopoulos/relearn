//! The corpus against the house form and the hedged-requirement reading
//! (`src/rule/form.rs`).
//!
//! `relearn lint` reports both as warnings for every rule, and a warning fails
//! no gate: `scripts/check.sh` runs `lint --deny error`. This file is what makes
//! part of each rule a control rather than a report
//! (`[R:signal-needs-a-consequence]`):
//!
//! * **A rule not on [`NOT_YET_IN_THE_FORM`] stays in the form.** Every other
//!   emitted rule must read as [`HouseForm`]. A new rule starts held, in any
//!   home, so a rule written outside the form fails here on arrival.
//! * **The list only shrinks.** Each tag on it must still name an emitted rule
//!   out of the form. When one is rewritten, or retired, this test fails until
//!   its tag comes off the list, so the hold extends by itself.
//! * **No emitted rule hedges a requirement** in its title or bold actions.
//!
//! The exemption is by tag rather than by home: a home-level list would leave
//! every new rule in a listed home unheld. Atticked rules are skipped: nothing
//! emits them, so nobody acts on them.

use std::path::Path;

use relearn::fsio;
use relearn::rule::{Emittability, HedgedRequirement, HouseForm, Rule};

/// Emitted rules not yet in the form. May only shrink. Measured 2026-12-21:
/// 53 of 248, in 12 homes; `relearn lint` names each one's gaps. 13 after the
/// rewrites of domain-rust, domain-project-files, domain-disclosure and
/// domain-low-latency took 40 of them into the form.
const NOT_YET_IN_THE_FORM: &[&str] = &[
    "R:a-default-argument-is-evaluated-once",
    "R:a-model-turn-is-for-judgment",
    "R:a-proof-never-weakens-the-claim",
    "R:a-speculated-path-deoptimises-when-the-input-changes",
    "R:a-token-is-verified-not-decoded",
    "R:catch-only-what-you-can-handle",
    "R:generate-guards-unversioned",
    "R:no-secrets-in-config-repo",
    "R:order-by-explicit-rank",
    "R:role-is-an-edge-property",
    "R:seeded-data-needs-a-migration",
    "R:verify-the-glyph-exists",
    "R:verify-tracked-after-move",
];

fn emitted_rules() -> Vec<Rule> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let library = fsio::load_rules(&root.join("rules"))
        .expect("the corpus loads")
        .validate()
        .expect("the corpus validates");
    library
        .rules()
        .iter()
        .filter(|rule| match rule.status().emittability() {
            Emittability::Emit => true,
            Emittability::Suppress => false,
        })
        .cloned() // allow:clone: the test owns its rules after the library is dropped
        .collect()
}

fn exempt(rule: &Rule) -> bool {
    NOT_YET_IN_THE_FORM.contains(&rule.tag().as_str())
}

#[test]
fn every_rule_not_exempted_reads_as_the_house_form() {
    let rules = emitted_rules();
    assert!(
        rules.len() > NOT_YET_IN_THE_FORM.len(),
        "fewer rules read than are exempted; the check measured nothing"
    );
    let out_of_form: Vec<String> = rules
        .iter()
        .filter(|rule| !exempt(rule))
        .filter_map(|rule| {
            HouseForm::read(rule.body()).err().map(|gaps| {
                let labels: Vec<&str> = gaps.gaps().iter().map(|g| g.label()).collect();
                format!("{}: {}", rule.tag().as_str(), labels.join("; "))
            })
        })
        .collect();
    assert!(
        out_of_form.is_empty(),
        "rules that do not read as the house form \
         ([R:a-rule-is-example-actions-and-check]):\n{}",
        out_of_form.join("\n")
    );
}

#[test]
fn every_exempted_rule_is_still_out_of_the_form() {
    let rules = emitted_rules();
    let still_out: Vec<&str> = rules
        .iter()
        .filter(|rule| HouseForm::read(rule.body()).is_err())
        .map(|rule| rule.tag().as_str())
        .collect();
    let stale: Vec<&str> = NOT_YET_IN_THE_FORM
        .iter()
        .copied()
        .filter(|tag| !still_out.contains(tag))
        .collect();
    assert!(
        stale.is_empty(),
        "these tags are exempted but name no emitted rule out of the form; take \
         them off NOT_YET_IN_THE_FORM so the hold covers them: {stale:?}"
    );
}

#[test]
fn no_emitted_rule_hedges_a_requirement() {
    let hedged: Vec<String> = emitted_rules()
        .iter()
        .flat_map(|rule| {
            HedgedRequirement::find(rule.title(), rule.body())
                .into_iter()
                .map(|h| format!("{} {:?} {:?}", rule.tag().as_str(), h.site(), h.hedge()))
                .collect::<Vec<_>>()
        })
        .collect();
    assert!(
        hedged.is_empty(),
        "titles or bold actions that hedge a requirement ([R:a-requirement-says-must]):\n{}",
        hedged.join("\n")
    );
}
