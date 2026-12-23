//! Property tests over generated rule sets (rust-typedd tier 2). These exercise
//! the whole public pipeline — parse/serialize round-trip and emitter
//! determinism — with `proptest`, which types alone cannot express: "for all
//! rules, serialize-then-parse is the identity" and "for all libraries, every
//! emitter is a deterministic function".

use std::collections::BTreeSet;

use proptest::prelude::*;

use relearn::emit;
use relearn::library::{Library, Validated};
use relearn::rule::{
    Approval, Approver, Authority, Body, ControlRef, Date, ErrorClass, Home, Incident, Origin,
    Recurrence, Rule, RuleTag, ScopeTag, SourceArtefact, SourceId, Status, Title, Version,
    parse_document, to_document,
};

/// Non-empty, edge-trimmed text (parsing trims, so generated values must have no
/// leading/trailing whitespace to round-trip). Includes `"` to exercise the
/// serializer's TOML escaping under proptest.
fn arb_text() -> impl Strategy<Value = String> {
    "[a-zA-Z0-9 .,()\"-]{1,40}"
        .prop_map(|s| s.trim().to_owned())
        .prop_filter("non-empty after trim", |s| !s.is_empty())
}

/// A well-shaped tag body (`R:` is added by the caller).
fn arb_tag_body() -> impl Strategy<Value = String> {
    proptest::string::string_regex("[a-z0-9][a-z0-9-]{0,20}").expect("valid tag-body regex")
}

/// A valid calendar date, generated safely (day <= 28 so every month is valid).
fn arb_date() -> impl Strategy<Value = Date> {
    (2000i32..=2100, 1u32..=12, 1u32..=28).prop_map(|(y, m, d)| {
        Date::parse(&format!("{y:04}-{m:02}-{d:02}")).expect("generated date is valid")
    })
}

/// Every home kind, `Org` included — so every property in this file (attic
/// leakage, the rules layer, path safety, emitter determinism) covers the new
/// variant rather than needing its own copy. A generator that omits a variant
/// silently narrows every property built on it.
fn arb_home() -> impl Strategy<Value = Home> {
    prop_oneof![
        Just(Home::global()),
        arb_text().prop_map(|n| Home::org(n).expect("non-empty org")),
        arb_text().prop_map(|n| Home::domain(n).expect("non-empty domain")),
        arb_text().prop_map(|p| Home::project(p).expect("non-empty project")),
    ]
}

/// Every origin kind, mandates included. The approval is fixed rather than
/// generated: what the properties here care about is that a mandate *has* one
/// and travels with it, not what it says.
///
/// Both codified shapes are generated, because they are two origins that share
/// one spelling. `Origin::as_str` returns `"codified"` for each, so a
/// round-trip that only ever saw the payload-free one would pass while the
/// serializer dropped every source in the corpus.
fn arb_origin() -> impl Strategy<Value = Origin> {
    prop_oneof![
        Just(Origin::Mined),
        Just(Origin::Codified(None)),
        arb_text().prop_map(|s| Origin::Codified(Some(
            SourceArtefact::parse(s).expect("non-empty source")
        ))),
        Just(Origin::Mandated(Approval::new(
            Approver::parse("the change board").expect("non-empty approver"),
            Date::parse("2026-07-11").expect("valid date"),
            ControlRef::parse("AC-6(9)").expect("non-empty control"),
        ))),
    ]
}

/// Every authority kind. Generated into the libraries the emitter properties
/// run over, so **every** one of them now asserts that a cached rule compiles
/// exactly like a local one — which is the point of caching, and the thing an
/// emitter must never learn to treat differently.
fn arb_authority() -> impl Strategy<Value = Authority> {
    let upstream = || {
        (
            Just(SourceId::parse("relearn-upstream").expect("valid source")),
            (0u32..50).prop_map(Version::new),
            arb_date(),
        )
    };
    prop_oneof![
        Just(Authority::local()),
        upstream().prop_map(|(from, version, pulled)| Authority::cached(from, version, pulled)),
        (upstream(), arb_date()).prop_map(|((from, version, pulled), adopted)| {
            Authority::adopted(from, version, pulled, adopted)
        }),
    ]
}

/// A well-formed destination: one or two controls of generated kind and name.
///
/// Generating `arb_text()` here stopped working the day `Controls` began parsing
/// at the perimeter, and that is the generator being **corrected rather than
/// weakened**: a destination was never free text, the type merely used to accept
/// it. Random prose would now exercise the parse failure over and over and never
/// reach the emitters these properties are about.
fn arb_destination() -> impl Strategy<Value = String> {
    let kind = prop_oneof![
        Just("type"),
        Just("compiler"),
        Just("lint"),
        Just("pack-property"),
        Just("pack-test"),
        Just("pack-detector"),
        Just("property"),
        Just("test"),
        Just("gate"),
        Just("hook"),
    ];
    let one = (
        kind,
        "[a-z][a-z0-9_]{0,12}",
        proptest::option::of("[a-z]{1,6}( [a-z]{1,6})?"),
    )
        .prop_map(|(kind, name, covers)| match covers {
            Some(covers) => format!("{kind}:{name} ({covers})"),
            None => format!("{kind}:{name}"),
        });
    proptest::collection::vec(one, 1..=2).prop_map(|parts| parts.join(" + "))
}

fn arb_status() -> impl Strategy<Value = Status> {
    prop_oneof![
        Just(Status::active()),
        (arb_destination(), arb_date())
            .prop_map(|(t, d)| Status::graduated(t, d).expect("a generated destination parses")),
        (arb_destination(), arb_text(), arb_date()).prop_map(|(b, u, d)| Status::partial(b, u, d)
            .expect("a generated destination and uncovered part parse")),
        (arb_text(), arb_date()).prop_map(|(r, d)| Status::attic(r, d).expect("non-empty reason")),
    ]
}

/// Zero to three recurrences, dates and text both generated. Zero is included
/// deliberately: the unrecurred rule is the overwhelmingly common shape and the
/// one whose rendering must not change.
fn arb_recurrences() -> impl Strategy<Value = Vec<Recurrence>> {
    proptest::collection::vec(
        (arb_date(), arb_text()).prop_map(|(date, incident)| {
            Recurrence::new(date, Incident::parse(incident).expect("non-empty incident"))
        }),
        0..3,
    )
}

/// A fully-arbitrary rule with the given tag body.
fn arb_rule(tag_body: String) -> impl Strategy<Value = Rule> {
    (
        arb_text(),
        arb_text(),
        arb_home(),
        arb_date(),
        arb_status(),
        arb_text(),
        arb_text(),
        arb_recurrences(),
        arb_origin(),
        arb_authority(),
    )
        .prop_map(
            move |(
                title,
                error_class,
                home,
                created,
                status,
                incident,
                body,
                recurrences,
                origin,
                authority,
            )| {
                // The parser refuses a graduation on the pack alone in a home
                // wider than one language, so no such rule is generated.
                let home = match &status {
                    Status::Graduated { to, .. }
                        if to.are_all_from_pack() && !home.may_be_one_language() =>
                    {
                        Home::domain("rust").expect("non-empty domain")
                    }
                    _ => home,
                };
                Rule::new(
                    RuleTag::parse(format!("R:{tag_body}")).expect("valid tag"),
                    Title::parse(title).expect("non-empty title"),
                    ErrorClass::parse(error_class).expect("non-empty error class"),
                    home,
                    created,
                    origin,
                    status,
                    Incident::parse(incident).expect("non-empty incident"),
                    Body::parse(body).expect("non-empty body"),
                    recurrences,
                    Vec::new(),
                    authority,
                    None,
                    Vec::new(),
                )
            },
        )
}

/// A validated library of up to six rules with distinct tags, varied homes, and
/// **varied statuses** (active / graduated / atticked). Distinct from
/// [`arb_library`] (all-active) because the emit-status policy — suppress
/// atticked, emit active + graduated — is only exercised when a library carries
/// a mix of lifecycle states.
fn arb_library_mixed() -> impl Strategy<Value = Library<Validated>> {
    proptest::collection::vec((arb_tag_body(), arb_home(), arb_text(), arb_status()), 0..6)
        .prop_map(|items| {
            let mut seen = BTreeSet::new();
            let mut rules = Vec::new();
            for (tag_body, home, text, status) in items {
                if !seen.insert(tag_body.clone()) {
                    continue; // keep tags distinct so validation succeeds
                }
                rules.push(Rule::new(
                    RuleTag::parse(format!("R:{tag_body}")).expect("valid tag"),
                    Title::parse(text).expect("non-empty title"),
                    ErrorClass::parse("error class").expect("non-empty error class"),
                    home,
                    Date::parse("2026-08-13").expect("valid date"),
                    Origin::Mined,
                    status,
                    Incident::parse("incident").expect("non-empty incident"),
                    Body::parse("body").expect("non-empty body"),
                    Vec::new(),
                    Vec::new(),
                    Authority::local(),
                    None,
                    Vec::new(),
                ));
            }
            Library::from_rules(rules)
                .validate()
                .expect("distinct tags validate")
        })
}

/// A validated library of up to five rules with distinct tags, varied homes and
/// statuses, and **varied recurrence histories** — some rules bitten, some not.
/// Distinct from the libraries above because the recurrence annotation is only
/// exercised when a library carries both kinds.
fn arb_library_recurring() -> impl Strategy<Value = Library<Validated>> {
    proptest::collection::vec(
        (
            arb_tag_body(),
            arb_home(),
            arb_text(),
            arb_status(),
            arb_recurrences(),
        ),
        0..5,
    )
    .prop_map(|items| {
        let mut seen = BTreeSet::new();
        let mut rules = Vec::new();
        for (tag_body, home, text, status, recurrences) in items {
            if !seen.insert(tag_body.clone()) {
                continue; // keep tags distinct so validation succeeds
            }
            rules.push(Rule::new(
                RuleTag::parse(format!("R:{tag_body}")).expect("valid tag"),
                Title::parse(text).expect("non-empty title"),
                ErrorClass::parse("error class").expect("non-empty error class"),
                home,
                Date::parse("2026-08-13").expect("valid date"),
                Origin::Mined,
                status,
                Incident::parse("incident").expect("non-empty incident"),
                Body::parse("body").expect("non-empty body"),
                recurrences,
                Vec::new(),
                Authority::local(),
                None,
                Vec::new(),
            ));
        }
        Library::from_rules(rules)
            .validate()
            .expect("distinct tags validate")
    })
}

/// The note a rule's recurrence history should produce, rebuilt independently of
/// `emit` so the property is checked against the *specification* rather than
/// against the implementation restating itself.
fn expected_recurrence_note(rule: &Rule) -> Option<String> {
    let latest = rule.recurrences().iter().map(Recurrence::date).max()?;
    Some(format!(
        "> Has recurred {} time(s) since it was written; most recently {latest}.",
        rule.recurrences().len()
    ))
}

/// The note a rule's audience should produce, rebuilt independently of `emit`
/// so the property is checked against the *specification* rather than against
/// the implementation restating itself. `None` for an unscoped rule: a rule
/// declaring no audience is emitted under every audience, so it has nothing to
/// announce and its bytes must not move.
fn expected_audience_note(rule: &Rule) -> Option<String> {
    let names: Vec<&str> = rule.applies_to().iter().map(ScopeTag::as_str).collect();
    let list = match names.as_slice() {
        [] => return None,
        [only] => (*only).to_owned(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    };
    let noun = if names.len() == 1 {
        "audience"
    } else {
        "audiences"
    };
    Some(format!("> Written for the {list} {noun}."))
}

/// The same library with every `applies_to` emptied and nothing else touched —
/// the control group both scope properties compare against.
fn without_scopes(lib: &Library<Validated>) -> Library<Validated> {
    Library::from_rules(
        lib.rules()
            .iter()
            .map(|r| {
                Rule::new(
                    r.tag().clone(), // allow:clone: the rebuilt rule owns its fields, and the source library must stay intact for the comparison
                    r.title().clone(), // allow:clone: same
                    r.error_class().clone(), // allow:clone: same
                    r.home().clone(), // allow:clone: same
                    r.created(),
                    r.origin().clone(),   // allow:clone: same
                    r.status().clone(),   // allow:clone: same
                    r.incident().clone(), // allow:clone: same
                    r.body().clone(),     // allow:clone: same
                    r.recurrences().to_vec(),
                    Vec::new(),
                    r.authority().clone(),           // allow:clone: same
                    r.published_incident().cloned(), // allow:clone: same
                    Vec::new(),
                )
            })
            .collect(),
    )
    .validate()
    .expect("the same tags still validate")
}

/// The note a rule naming a source artefact is expected to carry, without its
/// trailing blank line. `None` for every other origin.
///
/// Spelled out here rather than imported from `emit`, deliberately: a property
/// that asked the production function what to expect would agree with it
/// however wrong it was.
fn expected_source_note(rule: &Rule) -> Option<String> {
    rule.origin()
        .source()
        .map(|s| format!("> Written down from {}.", s.as_str()))
}

/// The same library with every codified rule's source removed and nothing else
/// touched — the control group the source properties compare against.
fn without_sources(lib: &Library<Validated>) -> Library<Validated> {
    Library::from_rules(
        lib.rules()
            .iter()
            .map(|r| {
                let origin = match r.origin() {
                    Origin::Codified(_) => Origin::Codified(None),
                    other => other.clone(), // allow:clone: the rebuilt rule owns its fields, and the source library must stay intact for the comparison
                };
                Rule::new(
                    r.tag().clone(),         // allow:clone: same
                    r.title().clone(),       // allow:clone: same
                    r.error_class().clone(), // allow:clone: same
                    r.home().clone(),        // allow:clone: same
                    r.created(),
                    origin,
                    r.status().clone(),   // allow:clone: same
                    r.incident().clone(), // allow:clone: same
                    r.body().clone(),     // allow:clone: same
                    r.recurrences().to_vec(),
                    r.applies_to().to_vec(),
                    r.authority().clone(),           // allow:clone: same
                    r.published_incident().cloned(), // allow:clone: same
                    Vec::new(),
                )
            })
            .collect(),
    )
    .validate()
    .expect("the same tags still validate")
}

/// A validated library whose rules carry every origin shape, sources included.
fn arb_library_sourced() -> impl Strategy<Value = Library<Validated>> {
    proptest::collection::vec((arb_tag_body(), arb_home(), arb_text(), arb_origin()), 0..5)
        .prop_map(|items| {
            let mut seen = BTreeSet::new();
            let mut rules = Vec::new();
            for (tag_body, home, text, origin) in items {
                if !seen.insert(tag_body.clone()) {
                    continue; // keep tags distinct so validation succeeds
                }
                rules.push(Rule::new(
                    RuleTag::parse(format!("R:{tag_body}")).expect("valid tag"),
                    Title::parse(text).expect("non-empty title"),
                    ErrorClass::parse("error class").expect("non-empty error class"),
                    home,
                    Date::parse("2026-09-18").expect("valid date"),
                    origin,
                    Status::active(),
                    Incident::parse("incident").expect("non-empty incident"),
                    Body::parse("body").expect("non-empty body"),
                    Vec::new(),
                    Vec::new(),
                    Authority::local(),
                    None,
                    Vec::new(),
                ));
            }
            Library::from_rules(rules)
                .validate()
                .expect("distinct tags validate")
        })
}

/// The tags of every atticked rule in a library.
fn atticked_tags(lib: &Library<Validated>) -> BTreeSet<String> {
    lib.rules()
        .iter()
        .filter(|r| matches!(r.status(), Status::Attic { .. }))
        .map(|r| r.tag().as_str().to_owned())
        .collect()
}

/// A validated library of up to five rules with distinct tags and varied homes.
fn arb_library() -> impl Strategy<Value = Library<Validated>> {
    proptest::collection::vec((arb_tag_body(), arb_home(), arb_text()), 0..5).prop_map(|items| {
        let mut seen = std::collections::BTreeSet::new();
        let mut rules = Vec::new();
        for (tag_body, home, text) in items {
            if !seen.insert(tag_body.clone()) {
                continue; // keep tags distinct so validation succeeds
            }
            rules.push(Rule::new(
                RuleTag::parse(format!("R:{tag_body}")).expect("valid tag"),
                Title::parse(text).expect("non-empty title"),
                ErrorClass::parse("error class").expect("non-empty error class"),
                home,
                Date::parse("2026-08-13").expect("valid date"),
                Origin::Mined,
                Status::active(),
                Incident::parse("incident").expect("non-empty incident"),
                Body::parse("body").expect("non-empty body"),
                Vec::new(),
                Vec::new(),
                Authority::local(),
                None,
                Vec::new(),
            ));
        }
        Library::from_rules(rules)
            .validate()
            .expect("distinct tags validate")
    })
}

/// Zero to three distinct, well-shaped scopes. **Zero is included deliberately
/// and is the shape that matters most**: the unscoped rule is the entire
/// existing corpus, and its rendering and its emission must both be unchanged.
fn arb_scopes() -> impl Strategy<Value = Vec<ScopeTag>> {
    proptest::collection::vec(
        proptest::string::string_regex("[a-z][a-z0-9-]{0,12}").expect("valid scope regex"),
        0..3,
    )
    .prop_map(|names| {
        let mut seen = BTreeSet::new();
        names
            .into_iter()
            // Duplicates are a parse error, so a generated rule must not carry
            // one — the generator models a *valid* rule, not any rule.
            .filter(|n| seen.insert(n.clone()))
            .map(|n| ScopeTag::parse(n).expect("generated scope is well-shaped"))
            .collect()
    })
}

/// A validated library of up to five rules with varied homes and **varied
/// audiences** — some scoped, some not. The mix is the point: a filter tested
/// only against scoped rules would never notice that it was dropping unscoped
/// ones, which is the failure the safety default exists to prevent.
fn arb_library_scoped() -> impl Strategy<Value = Library<Validated>> {
    proptest::collection::vec((arb_tag_body(), arb_home(), arb_text(), arb_scopes()), 0..5)
        .prop_map(|items| {
            let mut seen = BTreeSet::new();
            let mut rules = Vec::new();
            for (tag_body, home, text, applies_to) in items {
                if !seen.insert(tag_body.clone()) {
                    continue; // keep tags distinct so validation succeeds
                }
                rules.push(Rule::new(
                    RuleTag::parse(format!("R:{tag_body}")).expect("valid tag"),
                    Title::parse(text).expect("non-empty title"),
                    ErrorClass::parse("error class").expect("non-empty error class"),
                    home,
                    Date::parse("2026-09-13").expect("valid date"),
                    Origin::Mined,
                    Status::active(),
                    Incident::parse("incident").expect("non-empty incident"),
                    Body::parse("body").expect("non-empty body"),
                    Vec::new(),
                    applies_to,
                    Authority::local(),
                    None,
                    Vec::new(),
                ));
            }
            Library::from_rules(rules)
                .validate()
                .expect("distinct tags validate")
        })
}

/// An arbitrary audience to narrow by, including the empty one (no `--scope`).
fn arb_audience() -> impl Strategy<Value = Vec<ScopeTag>> {
    arb_scopes()
}

proptest! {
    /// Serialize-then-parse is the identity: the neutral format is lossless over
    /// tag, title, error class, home, created date, status (with payload), and
    /// body — including quotes that must be TOML-escaped.
    #[test]
    fn neutral_round_trip_preserves_the_rule(rule in arb_tag_body().prop_flat_map(arb_rule)) {
        let doc = to_document(&rule);
        let reparsed = parse_document(&doc).expect("a serialized rule must re-parse");
        prop_assert_eq!(reparsed, rule);
    }

    /// `applies_to` survives the neutral round trip for any generated scope
    /// set, **including the empty one** — which must serialize to no field at
    /// all, not to `applies_to = []`. An empty array would rewrite all
    /// fifty-two committed rules on the next build; `tests/corpus.rs` catches
    /// that over the real files and this catches it over generated ones.
    #[test]
    fn applies_to_survives_the_round_trip_and_empty_renders_nothing(
        tag_body in arb_tag_body(),
        scopes in arb_scopes(),
    ) {
        let rule = Rule::new(
            RuleTag::parse(format!("R:{tag_body}")).expect("valid tag"),
            Title::parse("A title").expect("non-empty title"),
            ErrorClass::parse("error class").expect("non-empty error class"),
            Home::global(),
            Date::parse("2026-09-13").expect("valid date"),
            Origin::Mined,
            Status::active(),
            Incident::parse("incident").expect("non-empty incident"),
            Body::parse("body").expect("non-empty body"),
            Vec::new(),
            scopes.clone(),
            Authority::local(),
            None,
            Vec::new(),
        );
        let doc = to_document(&rule);
        prop_assert_eq!(doc.contains("applies_to"), !scopes.is_empty());
        prop_assert_eq!(parse_document(&doc).expect("a serialized rule re-parses"), rule);
    }

    /// **The one that makes the safety default a fact.** For any library and any
    /// audience, narrowing by that audience keeps every rule that declares no
    /// `applies_to`, and every emitter's output for those rules is byte-identical
    /// to its output with no narrowing at all.
    ///
    /// Stated over emitted files rather than over the filtered library, because
    /// the claim a reader cares about is about the tree on disk: adding
    /// `applies_to` to one rule must never be able to change, or remove, what an
    /// existing build writes for a different rule.
    #[test]
    fn narrowing_never_touches_an_unscoped_rule(
        lib in arb_library_scoped(),
        audience in arb_audience(),
    ) {
        let unscoped = lib.filter(|r| !r.is_scoped());
        let narrowed = lib.filter(|r| r.serves(&audience));

        for rule in unscoped.rules() {
            prop_assert!(
                narrowed.rules().iter().any(|r| r.tag() == rule.tag()),
                "an unscoped rule was withheld by --scope, which is a lost correction"
            );
        }

        let unscoped_narrowed = narrowed.filter(|r| !r.is_scoped());
        prop_assert_eq!(emit::claude::emit(&unscoped_narrowed), emit::claude::emit(&unscoped));
        prop_assert_eq!(emit::cursor::emit(&unscoped_narrowed), emit::cursor::emit(&unscoped));
        prop_assert_eq!(emit::copilot::emit(&unscoped_narrowed), emit::copilot::emit(&unscoped));
        prop_assert_eq!(emit::agents::emit(&unscoped_narrowed), emit::agents::emit(&unscoped));
        prop_assert_eq!(
            every_rules_layer(&unscoped_narrowed),
            every_rules_layer(&unscoped)
        );
    }

    /// An empty audience — no `--scope` — narrows nothing at all, scoped rules
    /// included. The row of the table that is easiest to get wrong by treating
    /// "no audience requested" as "the empty audience".
    #[test]
    fn no_audience_emits_exactly_what_an_unnarrowed_build_emits(lib in arb_library_scoped()) {
        let narrowed = lib.filter(|r| r.serves(&[]));
        prop_assert_eq!(narrowed.len(), lib.len());
        prop_assert_eq!(emit::claude::emit(&narrowed), emit::claude::emit(&lib));
        prop_assert_eq!(emit::cursor::emit(&narrowed), emit::cursor::emit(&lib));
        prop_assert_eq!(emit::copilot::emit(&narrowed), emit::copilot::emit(&lib));
        prop_assert_eq!(emit::agents::emit(&narrowed), emit::agents::emit(&lib));
        prop_assert_eq!(every_rules_layer(&narrowed), every_rules_layer(&lib));
    }

    /// **An audience changes *whether* a rule is emitted and announces itself in
    /// the body — it can never change *where* a rule lands.** `Home` alone
    /// decides the path; stripping every `applies_to` from a library must leave
    /// the same set of files, from every emitter.
    ///
    /// This is the half of the old `scope_never_reaches_an_emitted_path_or_body`
    /// that survived the 2026-09-14 decision to let a scoped rule announce its
    /// audience. The body half is the property below, which pins the announcement
    /// as the *only* channel from `applies_to` into emitted text.
    #[test]
    fn scope_never_reaches_an_emitted_path(lib in arb_library_scoped()) {
        let stripped = without_scopes(&lib);
        for (scoped, plain) in [
            (emit::claude::emit(&lib), emit::claude::emit(&stripped)),
            (emit::cursor::emit(&lib), emit::cursor::emit(&stripped)),
            (emit::copilot::emit(&lib), emit::copilot::emit(&stripped)),
            (emit::agents::emit(&lib), emit::agents::emit(&stripped)),
            (every_rules_layer(&lib), every_rules_layer(&stripped)),
        ] {
            let with: Vec<&str> = scoped.iter().map(|f| f.path().as_str()).collect();
            let without: Vec<&str> = plain.iter().map(|f| f.path().as_str()).collect();
            prop_assert_eq!(with, without, "an audience moved a file");
        }
    }

    /// **The audience note is the only channel from `applies_to` into an emitted
    /// body.** Delete each scoped rule's announcement from the scoped build and
    /// what is left must be byte-identical to a build of the same library with
    /// every audience stripped.
    ///
    /// Stated this way round on purpose. "The note appears" is satisfied by an
    /// emitter that also leaked the audience into a heading, a front-matter field
    /// or a glob; only a whole-bytes subtraction says the announcement is the
    /// whole of the difference.
    #[test]
    fn scope_reaches_a_body_only_through_the_audience_note(lib in arb_library_scoped()) {
        let stripped = without_scopes(&lib);
        for (scoped, plain) in [
            (emit::claude::emit(&lib), emit::claude::emit(&stripped)),
            (emit::cursor::emit(&lib), emit::cursor::emit(&stripped)),
            (emit::copilot::emit(&lib), emit::copilot::emit(&stripped)),
            (emit::agents::emit(&lib), emit::agents::emit(&stripped)),
            (every_rules_layer(&lib), every_rules_layer(&stripped)),
        ] {
            prop_assert_eq!(scoped.len(), plain.len());
            for (file, bare) in scoped.iter().zip(plain.iter()) {
                let mut text = file.contents().to_owned();
                for tag in file.sources() {
                    let rule = lib
                        .rules()
                        .iter()
                        .find(|r| r.tag().as_str() == tag.as_str())
                        .expect("a file's source is a rule of the library");
                    if let Some(note) = expected_audience_note(rule) {
                        text = text.replacen(&format!("{note}\n\n"), "", 1);
                    }
                }
                prop_assert_eq!(
                    text,
                    bare.contents().to_owned(),
                    "{} differs from its unscoped twin by more than the audience note",
                    file.path().as_str()
                );
            }
        }
    }

    /// **An audience is announced in every emitted format, and only where there
    /// is one.** For any library, every file an emitter produces carries the
    /// announcement of each scoped rule it names as a source, and carries none
    /// for a rule that declares no audience.
    ///
    /// The wiredness artifact, exactly as `a_recurrence_is_annotated_in_every_
    /// emitted_format` is for recurrence: `audience_note` is one function and
    /// there are five independent splice sites, so a unit test of the function
    /// proves nothing about whether an emitter calls it.
    #[test]
    fn an_audience_is_announced_in_every_emitted_format(lib in arb_library_scoped()) {
        let outputs = [
            emit::claude::emit(&lib),
            emit::cursor::emit(&lib),
            emit::copilot::emit(&lib),
            emit::agents::emit(&lib),
            every_rules_layer(&lib),
        ];
        for files in &outputs {
            for file in files {
                let mut expected_notes = 0usize;
                for tag in file.sources() {
                    let rule = lib
                        .rules()
                        .iter()
                        .find(|r| r.tag().as_str() == tag.as_str())
                        .expect("a file's source is a rule of the library");
                    if let Some(note) = expected_audience_note(rule) {
                        expected_notes += 1;
                        prop_assert!(
                            file.contents().contains(&note),
                            "{} is scoped but {} carries no announcement for it",
                            tag.as_str(),
                            file.path().as_str()
                        );
                    }
                }
                // Counted, not merely "present": a concatenated file holds many
                // rules, so "an announcement appears somewhere" is the wrong
                // question. One per scoped source and no more is what says an
                // unscoped rule was not annotated as though it had an audience.
                prop_assert_eq!(
                    file.contents().matches("> Written for the ").count(),
                    expected_notes,
                    "{} carries the wrong number of audience announcements",
                    file.path().as_str()
                );
            }
        }
    }

    /// **A cached rule compiles exactly like a local one.** For any library,
    /// replacing every rule's authority with `Local` changes not one emitted
    /// byte — so no emitter reads the field, and a rule pulled from upstream
    /// reaches the instruction layer identically to one written here. That is
    /// the entire point of caching, and the property that stops an emitter
    /// learning to annotate, demote or skip a cache.
    #[test]
    fn authority_never_reaches_an_emitted_path_or_body(rule in arb_tag_body().prop_flat_map(arb_rule)) {
        let with = Library::from_rules(vec![rule.clone()]).validate().expect("one tag validates");
        let localised = Rule::new(
            rule.tag().clone(),
            rule.title().clone(),
            rule.error_class().clone(),
            rule.home().clone(),
            rule.created(),
            rule.origin().clone(),
            rule.status().clone(),
            rule.incident().clone(),
            rule.body().clone(),
            rule.recurrences().to_vec(),
            rule.applies_to().to_vec(),
            Authority::local(),
            None,
            Vec::new(),
        );
        let without = Library::from_rules(vec![localised]).validate().expect("one tag validates");

        prop_assert_eq!(emit::claude::emit(&with), emit::claude::emit(&without));
        prop_assert_eq!(emit::cursor::emit(&with), emit::cursor::emit(&without));
        prop_assert_eq!(emit::copilot::emit(&with), emit::copilot::emit(&without));
        prop_assert_eq!(emit::agents::emit(&with), emit::agents::emit(&without));
        prop_assert_eq!(every_rules_layer(&with), every_rules_layer(&without));
    }

    /// Every emitter is a deterministic function of the library: re-emitting the
    /// same library yields byte-identical output. This is the property the
    /// overwrite guard and "rebuild is a no-op" both rely on.
    #[test]
    fn emission_is_idempotent(lib in arb_library()) {
        prop_assert_eq!(emit::claude::emit(&lib), emit::claude::emit(&lib));
        prop_assert_eq!(emit::cursor::emit(&lib), emit::cursor::emit(&lib));
        prop_assert_eq!(emit::copilot::emit(&lib), emit::copilot::emit(&lib));
        prop_assert_eq!(emit::agents::emit(&lib), emit::agents::emit(&lib));
        prop_assert_eq!(every_rules_layer(&lib), every_rules_layer(&lib));
    }

    /// **Withdrawn guidance never leaks.** For any library, no atticked rule's
    /// tag appears in the provenance of any file any emitter produces — the
    /// whole-space form of "an active instruction file must not instruct a
    /// retired rule". `sources` (tags), not body substrings, is the honest check.
    #[test]
    fn atticked_rules_never_leak_into_any_emitter(lib in arb_library_mixed()) {
        let atticked = atticked_tags(&lib);
        let outputs = [
            emit::claude::emit(&lib),
            emit::cursor::emit(&lib),
            emit::copilot::emit(&lib),
            emit::agents::emit(&lib),
            every_rules_layer(&lib),
        ];
        for files in &outputs {
            for file in files {
                for tag in file.sources() {
                    prop_assert!(
                        !atticked.contains(tag.as_str()),
                        "atticked rule {} leaked into {}",
                        tag.as_str(),
                        file.path().as_str()
                    );
                }
            }
        }
    }

    /// **A control from the controls pack never costs a rule its text.** Whether
    /// a project installed the pack cannot be seen from here, so for any library
    /// every rule that names one, graduated ones included, is still written into
    /// every format with its body, and every mention of the control carries the
    /// condition it holds under.
    #[test]
    fn a_pack_control_never_costs_a_rule_its_text(lib in arb_library_mixed()) {
        let outputs = [
            emit::claude::emit(&lib),
            emit::cursor::emit(&lib),
            emit::copilot::emit(&lib),
            emit::copilot_paths::emit(&lib),
            emit::agents::emit(&lib),
            every_rules_layer(&lib),
        ];
        for rule in lib.rules() {
            let Some(controls) = rule.status().named_controls() else { continue };
            let (_, pack) = controls.by_reach();
            if pack.is_empty() {
                continue;
            }
            for (at, files) in outputs.iter().enumerate() {
                let mut file = files.iter().filter(|f| f.sources().contains(rule.tag())).peekable();
                // The rules layer holds no global or organisation home for any
                // rule; every other format must have written this one somewhere.
                let is_rules_layer = at == outputs.len() - 1;
                prop_assert!(is_rules_layer || file.peek().is_some(), "{} was not emitted", rule.tag());
                for f in file {
                    prop_assert!(f.contents().contains(rule.body().as_str()));
                    for control in &pack {
                        let name = control.to_string();
                        let says = f
                            .contents()
                            .lines()
                            .any(|l| l.starts_with("> ") && l.contains(&name) && l.contains("where the controls pack is installed"));
                        prop_assert!(says, "{name} is named without its condition in {}", f.path().as_str());
                    }
                }
            }
        }
    }

    /// **The hand-authored charter is never a target.** For any library, no
    /// emitter produces a file at the repository-root `CLAUDE.md` — the
    /// whole-space form of the collision fixed on 2026-08-22, when the project
    /// layer moved from that constant path to `.claude/rules/<home-slug>.md`.
    ///
    /// This is the artefact that keeps the fix fixed. A regression pointing any
    /// emitter back at the root charter fails here rather than being absorbed
    /// by the write-side marker guard, which is what hid the defect for months
    /// (`[R:prefer-by-construction]`).
    #[test]
    fn no_emitter_ever_targets_the_repo_root_claude_md(lib in arb_library_mixed()) {
        let outputs = [
            emit::claude::emit(&lib),
            emit::cursor::emit(&lib),
            emit::copilot::emit(&lib),
            emit::agents::emit(&lib),
            every_rules_layer(&lib),
        ];
        for files in &outputs {
            for file in files {
                prop_assert_ne!(
                    file.path().as_str(),
                    "CLAUDE.md",
                    "an emitter targeted the hand-authored project charter"
                );
            }
        }
    }

    /// **A recurrence reaches every emitted format, and only where it is real.**
    /// For any library, every file an emitter produces carries the recurrence
    /// note of each recurred rule it names as a source, and carries no note for a
    /// rule that has not recurred.
    ///
    /// This is the artifact that keeps the annotation wired. `recurrence_note`
    /// is one function, but there are five independent splice sites, and a unit
    /// test of the function proves nothing about whether an emitter calls it —
    /// the same shape of gap that let the project layer point at the root
    /// charter for months. Checked over the union of all five emitters' output.
    #[test]
    fn a_recurrence_is_annotated_in_every_emitted_format(lib in arb_library_recurring()) {
        let outputs = [
            emit::claude::emit(&lib),
            emit::cursor::emit(&lib),
            emit::copilot::emit(&lib),
            emit::agents::emit(&lib),
            every_rules_layer(&lib),
        ];
        for files in &outputs {
            for file in files {
                let mut expected_notes = 0usize;
                for tag in file.sources() {
                    let rule = lib
                        .rules()
                        .iter()
                        .find(|r| r.tag().as_str() == tag.as_str())
                        .expect("a file's source is a rule of the library");
                    if let Some(note) = expected_recurrence_note(rule) {
                        expected_notes += 1;
                        prop_assert!(
                            file.contents().contains(&note),
                            "{} has recurred but {} carries no note for it",
                            tag.as_str(),
                            file.path().as_str()
                        );
                    }
                }
                // Counted, not merely "absent": a concatenated file holds many
                // rules, so "no note anywhere" is the wrong question. One note
                // per recurred source and no more is what says a rule that has
                // never recurred was not annotated as though it had.
                prop_assert_eq!(
                    file.contents().matches("> Has recurred ").count(),
                    expected_notes,
                    "{} carries the wrong number of recurrence notes",
                    file.path().as_str()
                );
            }
        }
    }

    /// **The project layer is project-scoped.** Every file the `claude_rules`
    /// emitter produces lives under the directory it owns, is named for a home
    /// slug, and carries *only* the rules of that slug's home — so one
    /// repository's project layer can never absorb another project's rules
    /// (P2, one home per rule, enforced at the emission layer).
    ///
    /// Keyed on the slug rather than the `Home` because two distinct project
    /// paths may slugify alike; that collision is `lint`'s to report, and the
    /// slug is this emitter's identity either way.
    #[test]
    fn each_project_layer_file_carries_only_its_own_homes_rules(lib in arb_library_mixed()) {
        for file in every_rules_layer(&lib) {
            let path = file.path().as_str().to_owned();
            let slug = path
                .strip_prefix(".claude/rules/")
                .and_then(|s| s.strip_suffix(".md"))
                .ok_or_else(|| TestCaseError::fail(format!("unexpected path {path}")))?
                .to_owned();

            for tag in file.sources() {
                let rule = lib
                    .rules()
                    .iter()
                    .find(|r| r.tag() == tag)
                    .ok_or_else(|| TestCaseError::fail("provenance names a rule not in the library"))?;
                // Project and known-domain homes both reach this layer (2026-08-22);
                // `Global` does not — it already has an always-resident home, and a
                // second copy here would put one rule in two Claude files.
                prop_assert!(
                    matches!(rule.home(), Home::Project { .. } | Home::Domain { .. }),
                    "a global rule reached the rules layer: {}",
                    tag.as_str()
                );
                let rule_slug = emit::HomeSlug::of(rule.home());
                prop_assert_eq!(
                    rule_slug.as_str(),
                    slug.as_str(),
                    "rule {} does not belong to the home this file is named for",
                    tag.as_str()
                );
            }
        }
    }

    /// The suppression is exactly Attic — no over-suppression. The Copilot file
    /// concatenates every home, so its provenance must be precisely the set of
    /// non-atticked (active + graduated) rules: nothing withdrawn present,
    /// nothing in-force missing.
    #[test]
    fn active_and_graduated_rules_all_reach_copilot(lib in arb_library_mixed()) {
        let expected: BTreeSet<String> = lib
            .rules()
            .iter()
            .filter(|r| !matches!(r.status(), Status::Attic { .. }))
            .map(|r| r.tag().as_str().to_owned())
            .collect();
        let emitted: BTreeSet<String> = emit::copilot::emit(&lib)
            .iter()
            .flat_map(|f| f.sources())
            .map(|t| t.as_str().to_owned())
            .collect();
        prop_assert_eq!(emitted, expected);
    }

    /// **A rules file never carries an empty `paths:` list.** This is the whole-
    /// space form of the state `LoadSemantics` exists to make unrepresentable.
    ///
    /// The two readings of an empty glob list diverge silently across targets:
    /// Cursor reads a blank `globs` line as "no auto-attach", while a Claude rule
    /// file with `paths: []` loads at `session_start` — measured 2026-08-22, i.e.
    /// resident in every session, the exact opposite. A domain whose language has
    /// no known globs must therefore reach the assistant some other way, never as
    /// an empty glob list rendered into a file that then applies to everything.
    #[test]
    fn no_rules_file_ever_carries_an_empty_paths_list(lib in arb_library_mixed()) {
        for file in every_rules_layer(&lib) {
            prop_assert!(
                !file.contents().contains("paths: []"),
                "{} carries an empty paths list, which loads always",
                file.path().as_str()
            );
            prop_assert!(
                !file.contents().contains("paths:\n---"),
                "{} carries a paths key with no globs under it",
                file.path().as_str()
            );
        }
    }

    /// **An unknown-language domain never reaches the rules layer.** Its
    /// `LoadSemantics` is `OnRequest`, which the `paths:` front-matter has no
    /// spelling for — the target is two-state (always / glob-scoped) and cannot
    /// say "reachable by description only". Emitting it anyway would promote a
    /// rule meant to be asked for into one resident in every session.
    ///
    /// `arb_home` generates domain names from arbitrary text, so essentially
    /// every generated domain is unknown: this exercises the negative case hard.
    #[test]
    fn unknown_domains_never_reach_the_rules_layer(lib in arb_library_mixed()) {
        for file in every_rules_layer(&lib) {
            let is_unknown_domain_file = lib.rules().iter().any(|r| {
                matches!(r.home(), Home::Domain { .. })
                    && matches!(emit::LoadSemantics::for_home(r.home()), emit::LoadSemantics::OnRequest)
                    && file.sources().iter().any(|t| t == r.tag())
            });
            prop_assert!(
                !is_unknown_domain_file,
                "{} carries an on-request domain rule",
                file.path().as_str()
            );
        }
    }

    /// **A source reaches an emitted body only through the source note.** For
    /// any library, deleting each rule's expected note from every emitted file
    /// leaves output byte-identical to the same library with every source
    /// removed.
    ///
    /// The same shape as `scope_reaches_a_body_only_through_the_audience_note`,
    /// and it holds the same line: provenance annotates, it never rewrites. An
    /// emitter that began interpolating the artefact into a body, reordering
    /// around it, or suppressing a rule that names one would fail here even
    /// though every note was still present and correct.
    #[test]
    fn a_source_reaches_a_body_only_through_the_source_note(lib in arb_library_sourced()) {
        let stripped = without_sources(&lib);
        for (sourced, plain) in [
            (emit::claude::emit(&lib), emit::claude::emit(&stripped)),
            (emit::cursor::emit(&lib), emit::cursor::emit(&stripped)),
            (emit::copilot::emit(&lib), emit::copilot::emit(&stripped)),
            (emit::agents::emit(&lib), emit::agents::emit(&stripped)),
            (every_rules_layer(&lib), every_rules_layer(&stripped)),
        ] {
            prop_assert_eq!(sourced.len(), plain.len());
            for (file, bare) in sourced.iter().zip(plain.iter()) {
                let mut text = file.contents().to_owned();
                for tag in file.sources() {
                    let rule = lib
                        .rules()
                        .iter()
                        .find(|r| r.tag().as_str() == tag.as_str())
                        .expect("a file's source is a rule of the library");
                    if let Some(note) = expected_source_note(rule) {
                        text = text.replacen(&format!("{note}\n\n"), "", 1);
                    }
                }
                prop_assert_eq!(
                    text,
                    bare.contents().to_owned(),
                    "{} differs from its sourceless twin by more than the source note",
                    file.path().as_str()
                );
            }
        }
    }

    /// **An artefact is announced in every emitted format, and only where there
    /// is one.** Every file an emitter produces carries the announcement of each
    /// sourced rule it names as a source, and carries none for a rule that names
    /// no artefact.
    ///
    /// The wiredness artifact: `source_note` is one function and there are five
    /// independent splice sites, so a unit test of the function proves nothing
    /// about whether an emitter calls it. `[R:wired-artifact]`
    #[test]
    fn an_artefact_is_announced_in_every_emitted_format(lib in arb_library_sourced()) {
        let outputs = [
            emit::claude::emit(&lib),
            emit::cursor::emit(&lib),
            emit::copilot::emit(&lib),
            emit::agents::emit(&lib),
            every_rules_layer(&lib),
        ];
        for files in &outputs {
            for file in files {
                let mut expected_notes = 0usize;
                for tag in file.sources() {
                    let rule = lib
                        .rules()
                        .iter()
                        .find(|r| r.tag().as_str() == tag.as_str())
                        .expect("a file's source is a rule of the library");
                    if let Some(note) = expected_source_note(rule) {
                        expected_notes += 1;
                        prop_assert!(
                            file.contents().contains(&note),
                            "{} names an artefact but {} carries no announcement for it",
                            tag.as_str(),
                            file.path().as_str()
                        );
                    }
                }
                // Counted, not merely "present", for the reason the audience
                // twin is: a concatenated file holds many rules, so "an
                // announcement appears somewhere" is the wrong question and a
                // file-wide negative is simply false the moment one rule in it
                // names an artefact. One per sourced rule and no more is what
                // says an unsourced rule was not annotated as though it cited
                // something. The first version of this property asserted the
                // negative file-wide and proptest produced the two-rule
                // counterexample on the eighth case.
                prop_assert_eq!(
                    file.contents().matches("> Written down from ").count(),
                    expected_notes,
                    "{} carries the wrong number of artefact announcements",
                    file.path().as_str()
                );
            }
        }
    }
}

/// Every rules layer the library could fill — the user's and each project's —
/// each emitted for its own destination and concatenated. For pins about the
/// shape of a rules-layer file, which hold in whichever layer it lands; no
/// build writes this union to one place.
fn every_rules_layer(
    lib: &relearn::library::Library<relearn::library::Validated>,
) -> Vec<relearn::emit::OutputFile> {
    use relearn::emit::claude_rules::{RulesLayer, emit as emit_layer};
    let mut layers = vec![RulesLayer::User];
    for rule in lib.rules() {
        if let relearn::rule::Home::Project { path } = rule.home() {
            let layer = RulesLayer::project(path.as_str()).expect("a project path is non-empty");
            if !layers.contains(&layer) {
                layers.push(layer);
            }
        }
    }
    layers.iter().flat_map(|l| emit_layer(lib, l)).collect()
}
