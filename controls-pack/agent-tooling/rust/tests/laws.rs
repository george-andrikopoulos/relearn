//! Laws of the types here, for every input. Copy the ones whose function you wrote yourself, and call yours.
#![allow(
    clippy::disallowed_methods,
    reason = "a test makes files that a tool must not reach"
)]
use agent_types::{
    answer::{Answer, Clip},
    command::{Allow, Approved, Verdict},
    history::{Call, History, Turn},
    name::{Limit, Names},
};
use cap_std::{ambient_authority, fs::Dir};
use proptest::prelude::*;
use std::{collections::BTreeSet, fs, path::PathBuf, time::Duration};

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("agent-types-{name}-{}", std::process::id()));
    drop(fs::remove_dir_all(&dir));
    fs::create_dir_all(&dir).unwrap();
    dir
}

proptest! {
    /// [R:a-tool-call-keeps-its-result]: whatever is kept, each call has its result in the next message.
    #[test]
    fn every_cut_keeps_whole_pairs(kinds in prop::collection::vec(0usize..4, 0..12), keep in 0usize..14) {
        let mut history = History::default();
        for (i, calls) in kinds.iter().enumerate() {
            let worked = (0..*calls).map(|n| Call::new(format!("{i}-{n}"), "t", serde_json::json!({}))
                .answered(Answer::done("x", Clip::DEFAULT))).collect();
            history.push(Turn::tools("", worked).unwrap_or(Turn::User("hello".into())));
        }
        let sent = history.last(keep).messages();
        let ids = |m: &serde_json::Value, key: &str| -> BTreeSet<String> {
            m["content"].as_array().into_iter().flatten()
                .filter_map(|p| p.get(key)?.as_str().map(str::to_owned)).collect()
        };
        for i in 0..sent.len() {
            let results = sent.get(i + 1).map(|m| ids(m, "tool_use_id")).unwrap_or_default();
            prop_assert_eq!(ids(&sent[i], "id"), results);
        }
        prop_assert!(sent.first().is_none_or(|m| ids(m, "tool_use_id").is_empty()));
    }

    /// [R:a-tool-name-is-short-and-unique]: two pairs never share a name, and every name fits.
    #[test]
    fn two_tools_never_share_a_name(pairs in prop::collection::btree_set(("[a_.]{1,4}", "[a_.]{1,30}"), 1..20)) {
        let mut names = Names::new(Limit::new(24).unwrap());
        for (server, tool) in &pairs {
            let name = names.add(server, tool).map_err(|e| TestCaseError::fail(e.to_string()))?;
            prop_assert!(name.as_str().len() <= 24);
            prop_assert!(name.as_str().chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-'));
            prop_assert_eq!(names.find(name.as_str()), Some((server.as_str(), tool.as_str())));
        }
    }

    /// [R:a-tool-answer-has-a-size-limit]: the limit holds for what is sent, and a cut says so.
    #[test]
    fn an_answer_fits_on_the_wire(text in "(\n|\"|\u{1b}|é|a|日){0,2000}", bytes in 400usize..3000, lines in 3usize..90) {
        let out = Clip::new(lines, bytes).unwrap().apply(&text);
        prop_assert!(serde_json::to_string(&out).unwrap().len() <= bytes + 2); // the two quotes
        prop_assert!(out.lines().count() <= lines + 1);
        prop_assert!(out == text || out.contains("[truncated: "));
    }

    /// [R:an-approval-covers-every-command-in-the-text]: what runs is the words that were judged, and no others.
    #[test]
    fn nothing_rides_along(rest in "[ -~\n\t]{0,20}") {
        let allow = Allow::default().command(&["git", "status"], &["--short"]);
        let line = format!("git status{rest}");
        if let Verdict::Run(_) = allow.judge(&line) {
            let special = "\n\t;&|<>$`()\\'\"*?%^~{}#!";
            prop_assert!(!line.contains(|c| special.contains(c)), "a special character ran");
            prop_assert!(rest.is_empty() || rest.starts_with(' '));
        }
    }
}

/// [R:a-file-tool-checks-the-path-after-its-links], against a real link.
#[test]
fn a_link_out_of_the_workspace_does_not_open() {
    let top = scratch("links");
    for d in ["work", "work-old", "outside"] {
        fs::create_dir(top.join(d)).unwrap();
        fs::write(top.join(d).join("k"), d).unwrap();
    }
    #[cfg(unix)]
    std::os::unix::fs::symlink(top.join("outside"), top.join("work/link")).unwrap();
    #[cfg(windows)]
    let made = std::process::Command::new("cmd")
        .args(["/c", "mklink", "/J"])
        .arg(top.join("work\\link"))
        .arg(top.join("outside"))
        .output()
        .unwrap();
    #[cfg(windows)]
    assert!(made.status.success(), "no junction, so nothing was tried");
    assert_eq!(
        fs::read_to_string(top.join("work/link/k")).unwrap(),
        "outside"
    ); // the raw call follows it
    let work = Dir::open_ambient_dir(top.join("work"), ambient_authority()).unwrap();
    assert_eq!(work.read_to_string("k").unwrap(), "work");
    for path in [
        "link/k",
        "../work-old/k",
        "../outside/k",
        "link/../../outside/k",
    ] {
        assert!(work.read_to_string(path).is_err(), "read {path}");
        assert!(work.write(path, "x").is_err(), "wrote {path}");
    }
    assert!(work.read_to_string(top.join("outside/k")).is_err());
    assert_eq!(
        fs::read_to_string(top.join("outside/k")).unwrap(),
        "outside"
    );
    drop(work);
    fs::remove_dir_all(&top).unwrap();
}

/// [R:a-stopped-command-takes-its-children]: a grandchild that writes a byte every tenth of a second falls silent.
#[test]
fn a_stop_reaches_the_grandchild() {
    let dir = scratch("group");
    let beats = dir.join("beats");
    let words = if cfg!(windows) {
        // Two files, because cmd does not read the \" with which Rust quotes an argument.
        let (parent, child) = (dir.join("parent.bat"), dir.join("child.bat"));
        let beat = format!("@echo x>>\"{}\"", beats.display());
        fs::write(
            &child,
            format!(":again\r\n{beat}\r\n@ping -n 1 -w 100 192.0.2.1 >nul\r\n@goto again\r\n"),
        )
        .unwrap();
        let start = format!("@start /b cmd /c \"{}\"", child.display());
        fs::write(
            &parent,
            format!("{start}\r\n@ping -n 60 127.0.0.1 >nul\r\n"),
        )
        .unwrap();
        [
            "cmd".to_owned(),
            "/c".to_owned(),
            parent.display().to_string(),
        ]
    } else {
        let script = format!(
            "(while :; do echo x >> '{}'; sleep 0.1; done) & sleep 60",
            beats.display()
        );
        ["sh".to_owned(), "-c".to_owned(), script]
    };
    let size = || fs::metadata(&beats).map_or(0, |m| m.len());
    let group = Approved::by_the_user(words.to_vec())
        .unwrap()
        .start()
        .unwrap();
    for _ in 0..100 {
        if size() > 0 {
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(
        size() > 0,
        "the grandchild did not start, so nothing was tried"
    );
    assert_eq!(group.finish(Duration::from_millis(200)).unwrap(), None);
    std::thread::sleep(Duration::from_millis(300));
    let then = size();
    std::thread::sleep(Duration::from_millis(700));
    assert_eq!(size(), then, "it still writes");
    fs::remove_dir_all(&dir).unwrap();
}
