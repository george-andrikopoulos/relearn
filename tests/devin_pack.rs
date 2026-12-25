//! `devin-pack/` is written by hand, so no `verify` reads it. This reads the one
//! thing that fails without a word: Devin loads a plugin's root `AGENTS.md` only
//! when the manifest's `rules` lists it, and once `rules` is there it loads
//! nothing that `rules` leaves out.
//! <https://docs.devin.ai/cli/extensibility/plugins/overview.md>, read 2026-12-25.
//!
//! Whether the port still says what the relearn skill says is not checked here:
//! `scripts/devin-port-drift.sh` asks when either has changed.

use std::fs;
use std::path::{Path, PathBuf};

fn pack() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("devin-pack")
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

#[test]
fn the_manifest_lists_every_rule_the_pack_carries() {
    let manifest: serde_json::Value =
        serde_json::from_str(&read(&pack().join(".devin-plugin/plugin.json")))
            .expect("the manifest is JSON");
    let listed: Vec<&str> = manifest["rules"]
        .as_array()
        .expect("the manifest lists its rules")
        .iter()
        .map(|v| v.as_str().expect("each rule is a path"))
        .collect();
    for path in &listed {
        assert!(pack().join(path).exists(), "{path} is listed and not there");
    }
    for carried in ["AGENTS.md", "rules"] {
        assert!(listed.contains(&carried), "{carried} is there, not listed");
    }
}

#[test]
fn every_rule_says_when_it_loads_and_every_skill_has_its_folders_name() {
    for entry in fs::read_dir(pack().join("rules")).expect("the rules folder") {
        let path = entry.expect("a rule file").path();
        let text = read(&path);
        let head = text.split("---").nth(1).expect("front matter");
        assert!(head.contains("\ntrigger: "), "{}", path.display());
    }
    for entry in fs::read_dir(pack().join("skills")).expect("the skills folder") {
        let dir = entry.expect("a skill folder").path();
        let name = dir.file_name().expect("a name").to_string_lossy();
        let text = read(&dir.join("SKILL.md"));
        let head = text.split("---").nth(1).expect("front matter");
        assert!(head.contains(&format!("\nname: {name}\n")), "{name}");
    }
}

/// Devin has no way to leave one skill of a folder out, so the folder that the
/// manifest names holds what installs: every shared home, and no `project-*`.
#[test]
fn the_rules_plugin_installs_every_shared_skill_and_no_projects() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let folder = root.join("claude-pack").join(
        serde_json::from_str::<serde_json::Value>(&read(
            &root.join("claude-pack/.devin-plugin/plugin.json"),
        ))
        .expect("JSON")["skills"]
            .as_str()
            .expect("one folder of skills"),
    );
    let names = |dir: &Path| -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(dir)
            .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
            .map(|entry| entry.expect("a skill folder").file_name())
            .map(|name| name.to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    };
    let mut shared = names(&root.join("skills"));
    let all = shared.len();
    shared.retain(|name| !name.starts_with("project-"));
    assert!(
        shared.len() < all,
        "the library has project skills to leave out"
    );
    assert_eq!(names(&folder), shared);
}

#[test]
fn the_two_plugins_have_names_of_their_own() {
    let manifest = |folder: &str| -> serde_json::Value {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join(folder);
        serde_json::from_str(&read(&root.join(".devin-plugin/plugin.json"))).expect("JSON")
    };
    let (the_loop, the_rules) = (manifest("devin-pack"), manifest("claude-pack"));
    assert_eq!(the_loop["name"], "relearn");
    assert_eq!(the_rules["name"], "relearn-rules");
    assert_eq!(the_rules["skills"], "skills");
    assert_eq!(the_rules["version"], env!("CARGO_PKG_VERSION"));
}
