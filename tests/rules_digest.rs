//! The digest form of the rules layer, read against the real corpus.
//!
//! A digest is meant to make a path-scoped layer cheaper to keep resident
//! without dropping any rule from it. Both halves are held here on the corpus
//! itself, because a unit test on a two-line rule shows neither: the note a
//! digest opens with is longer than what it saves on a rule that small.

use std::path::Path;

use relearn::emit::claude_rules::{self, RulesForm, RulesLayer};
use relearn::fsio;
use relearn::library::{Library, Validated};

fn corpus() -> Library<Validated> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    fsio::load_rules(&root.join("rules"))
        .expect("the corpus loads")
        .validate()
        .expect("the corpus validates")
}

/// Every rule in a full layer file is in the digest of the same file, under
/// the same heading: the digest shortens a rule and never drops one.
#[test]
fn the_digest_carries_every_rule_the_full_layer_carries() {
    let library = corpus();
    let full = claude_rules::emit_as(&library, &RulesLayer::User, RulesForm::Full);
    let digest = claude_rules::emit_as(&library, &RulesLayer::User, RulesForm::Digest);
    assert_eq!(full.len(), digest.len(), "one digest file per full file");
    for (f, d) in full.iter().zip(&digest) {
        assert_eq!(f.path(), d.path());
        assert_eq!(f.sources(), d.sources(), "{}", f.path().as_str());
        for tag in f.sources() {
            let heading = format!("[{}]\n", tag.as_str());
            assert!(
                d.contents().contains(&heading),
                "{} lost {} in the digest",
                d.path().as_str(),
                tag.as_str()
            );
        }
    }
}

/// Every layer file is smaller as a digest, so the form does what it is for on
/// the homes that exist. A home whose rules are all outside the house form
/// would only grow by the note; none exists today, and this fails if one does.
#[test]
fn every_digest_file_is_smaller_than_its_full_file() {
    let library = corpus();
    let full = claude_rules::emit_as(&library, &RulesLayer::User, RulesForm::Full);
    let digest = claude_rules::emit_as(&library, &RulesLayer::User, RulesForm::Digest);
    for (f, d) in full.iter().zip(&digest) {
        assert!(
            d.contents().len() < f.contents().len(),
            "{}: digest {} bytes, full {} bytes",
            f.path().as_str(),
            d.contents().len(),
            f.contents().len()
        );
    }
}
