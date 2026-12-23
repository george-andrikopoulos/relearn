//! Laws for the types that hold a value: money, a finding, a generated file, a level.
#![cfg(not(loom))]
#![allow(
    clippy::disallowed_methods,
    reason = "a test makes the foreign files itself"
)]
#![allow(clippy::arithmetic_side_effects, reason = "i128 sums of i64 values")]
use house_types::{
    depth::{Level, TooDeep},
    finding::Finding,
    generated::{GenerateError, Plan},
    money::Money,
};
use proptest::prelude::*;
use std::{fs, num::NonZeroU32};

fn minor(m: Money) -> i128 {
    m.to_string().replace('.', "").parse().unwrap()
}

proptest! {
    #[test]
    fn the_parts_of_a_split_add_up_and_differ_by_one_at_most(amount: i64, parts in 1u32..400) {
        let split = Money::from_minor(amount).split(NonZeroU32::new(parts).unwrap());
        prop_assert_eq!(split.len(), parts as usize);
        prop_assert_eq!(split.iter().copied().map(minor).sum::<i128>(), i128::from(amount));
        let (low, high) = (split.iter().min().unwrap(), split.iter().max().unwrap());
        prop_assert!(minor(*high) - minor(*low) <= 1);
    }

    #[test]
    fn an_amount_is_read_back_as_it_was_written(amount: i64) {
        let m = Money::from_minor(amount);
        prop_assert_eq!(m.to_string().parse(), Ok(m));
    }

    #[test]
    fn no_field_of_a_finding_holds_the_match(
        found in "[A-Z]{4,12}", before in "[a-z/]{0,9}", after in "[a-z/]{0,9}", in_path: bool, line: usize,
    ) {
        let path = if in_path { format!("{before}{}{after}", found.to_lowercase()) } else { format!("{before}{after}") };
        let f = Finding::new(&path, line, &found);
        for shown in [f.to_string(), format!("{f:?}")] {
            prop_assert!(!shown.to_lowercase().contains(&found.to_lowercase()));
        }
    }

    #[test]
    fn a_level_ends_after_its_limit(limit: u16) {
        let mut level = Level::with_limit(limit);
        for _ in 0..limit { level = level.below().unwrap(); }
        prop_assert_eq!(level.below().unwrap_err(), TooDeep { limit });
    }
}

#[test]
fn one_foreign_file_stops_the_whole_run_before_the_first_write() {
    let dir = std::env::temp_dir().join(format!("ht-values-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let (new, ours, theirs) = (dir.join("a"), dir.join("b"), dir.join("c"));
    fs::write(&ours, "old\nMARK\n").unwrap();
    fs::write(&theirs, "by hand, about the MARK line\n").unwrap();
    let plan = |with_theirs: bool| {
        let p = Plan::new("MARK")
            .file(new.clone(), "1".into())
            .file(ours.clone(), "2".into());
        if with_theirs {
            p.file(theirs.clone(), "3".into())
        } else {
            p
        }
    };
    match plan(true).check() {
        Err(GenerateError::NotOurs(p)) => assert_eq!(p, std::slice::from_ref(&theirs)),
        Err(e) => panic!("{e}"),
        Ok(_) => panic!("a file without the mark was accepted"),
    }
    assert!(!new.exists());
    assert_eq!(fs::read_to_string(&ours).unwrap(), "old\nMARK\n");
    plan(false).check().unwrap().write().unwrap();
    assert_eq!(fs::read_to_string(&ours).unwrap(), "2\nMARK\n");
    fs::remove_dir_all(&dir).unwrap();
}
