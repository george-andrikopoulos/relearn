//! The corpus against the house form and the hedged-requirement reading
//! (`src/rule/form.rs`).
//!
//! `relearn lint` reports both as warnings for every rule, and a warning fails
//! no gate: `scripts/check.sh` runs `lint --deny error`. This file is what makes
//! part of each rule a control rather than a report
//! (`[R:signal-needs-a-consequence]`):
//!
//! * **Every emitted rule reads as [`HouseForm`]**, in any home, so a rule
//!   written outside the form fails here on arrival. There is no exemption
//!   list: the one this file carried (53 tags on 2026-12-21) reached zero on
//!   2026-12-22 and was removed with the test that made it shrink.
//! * **No emitted rule hedges a requirement** in its title or bold actions.
//!
//! Atticked rules are skipped: nothing emits them, so nobody acts on them.

use std::path::Path;

use relearn::fsio;
use relearn::rule::{Emittability, HedgedRequirement, HouseForm, Rule};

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

#[test]
fn every_emitted_rule_reads_as_the_house_form() {
    let rules = emitted_rules();
    assert!(
        !rules.is_empty(),
        "no emitted rule was read; the check measured nothing"
    );
    let out_of_form: Vec<String> = rules
        .iter()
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
