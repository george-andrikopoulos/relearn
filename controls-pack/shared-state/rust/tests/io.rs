//! Laws for code that reads, writes, cuts, joins and prints. Copy the ones whose function you wrote yourself, and
//! call yours in the place of ours.
#![allow(clippy::arithmetic_side_effects, reason = "small counts")]
use house_types::{
    address::Address,
    folder::Folder,
    parts::Key,
    progress::{Progress, blocks},
};
use proptest::prelude::*;
use std::{
    io::{self, Read, Write},
    num::NonZeroUsize,
};

/// A writer or reader that does nothing, for ever. It panics when it is asked again and again, so a loop without a
/// case for zero is a failed test and not a test that hangs.
struct Stuck {
    calls: u32,
}

impl Stuck {
    fn once_more(&mut self) -> usize {
        self.calls += 1;
        assert!(self.calls < 1000, "it asks for ever");
        0
    }
}
impl Write for Stuck {
    fn write(&mut self, _: &[u8]) -> io::Result<usize> {
        Ok(self.once_more())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
impl Read for Stuck {
    fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
        Ok(self.once_more())
    }
}

fn write_ours(w: &mut impl Write, data: &[u8]) -> io::Result<()> {
    let mut done = Progress::of(data.len());
    while let Some(left) = done.left() {
        done.advance(w.write(&data[left])?)?;
    }
    Ok(())
}

/// [R:a-count-of-zero-ends-the-loop]
#[test]
fn a_loop_ends_when_nothing_moves() {
    assert!(write_ours(&mut Stuck { calls: 0 }, b"data").is_err());
    let mut end = Stuck { calls: 0 };
    assert_eq!(end.read(&mut [0; 4]).unwrap(), 0); // call your reader here, with a file shorter than its header says
}

#[test]
#[should_panic(expected = "it asks for ever")]
fn the_loop_without_a_case_for_zero_is_seen() {
    let (data, mut w, mut at) = (b"data", Stuck { calls: 0 }, 0);
    while at < data.len() {
        at += w.write(&data[at..]).unwrap();
    }
}

/// [R:the-last-block-can-be-full]: with these lengths, and not with random ones.
#[test]
fn blocks_join_to_the_input_at_every_edge() {
    for size in 1..6 {
        for len in [0, 1, size - 1, size, size + 1, 2 * size, 2 * size + 1] {
            let all: Vec<_> = blocks(len, NonZeroUsize::new(size).unwrap()).collect();
            assert!(
                all.iter().all(|b| !b.is_empty() && b.len() <= size),
                "{len} {size}"
            );
            assert_eq!(all.len(), len.div_ceil(size), "{len} {size}");
            let joined: Vec<_> = all.into_iter().flatten().collect();
            assert_eq!(joined, (0..len).collect::<Vec<_>>());
        }
    }
}

proptest! {
    /// [R:a-key-marks-where-each-part-ends]: the parts can be read back, so two lists cannot share a key.
    #[test]
    fn a_key_gives_its_parts_back(parts in prop::collection::vec(prop::option::of("[a|:0]{0,3}"), 0..4)) {
        let key = Key::of(parts.iter().map(|p| p.as_deref()));
        let want: Vec<_> = parts.iter().map(|p| p.as_ref().map(String::as_bytes)).collect();
        prop_assert_eq!(key.parts(), want);
    }

    /// [R:a-path-prefix-ends-at-a-separator]: a sibling whose name begins the same is outside.
    #[test]
    fn a_longer_name_is_another_folder(name in "[a-z]{1,5}", more in "[a-z0-9._ -]{0,3}[a-z0-9]", rest in "[a-z]{1,5}") {
        let top = if cfg!(windows) { "C:/" } else { "/" };
        let folder = Folder::new(format!("{top}{name}")).unwrap();
        prop_assert!(folder.holds(format!("{top}{name}/{rest}")), "a file in the folder");
        prop_assert!(!folder.holds(format!("{top}{name}{more}/{rest}")), "another folder with a longer name");
        prop_assert!(!folder.holds(format!("{top}{name}/../{rest}")), "a way out");
        prop_assert!(!folder.holds(&rest));
    }

    /// [R:a-url-can-hold-a-password]: whatever is in it, three letters of the password are not printed.
    #[test]
    fn an_address_prints_no_password(secret in "[A-Z@%:/?#&=\\\\ .-]{3,12}", user in "[a-z]{0,3}", form in 0..3) {
        let text = match form {
            0 => format!("https://{user}:{secret}@h.example:81/x"),
            1 => format!("https://h.example/x?token={secret}"),
            _ => format!("https://{secret}@h.example"),
        };
        let shown = format!("{0} {0:?}", Address::new(&text));
        let letters = |s: &str| s.chars().filter(char::is_ascii_uppercase).count();
        prop_assert_eq!(letters(&shown), 0, "{}", shown);
    }
}
