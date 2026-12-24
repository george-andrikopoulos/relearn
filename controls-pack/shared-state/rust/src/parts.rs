//! `[R:a-key-marks-where-each-part-ends]`: a key made of parts, each with its length before it. Two different lists of
//! parts give two keys, whatever is in them. Where the language can hold it, a tuple or a struct is simpler still.
//!
//! ```
//! use house_types::parts::Key;
//! assert_ne!(Key::of(["ab", "c"]), Key::of(["a", "bc"]));
//! assert_ne!(Key::of([Some("")]), Key::of([None::<&str>]));      // empty is not absent
//! assert_eq!(Key::of(["a", "bc"]).parts().len(), 2);
//! ```
//! A joined text is no key:
//! ```compile_fail,E0308
//! # use house_types::parts::Key;
//! let mut cache = std::collections::BTreeMap::<Key, u32>::new();
//! cache.insert(format!("{}{}", "user", "password"), 1);
//! ```
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Key(Vec<u8>);

/// One part of a key: a text, some bytes, or something that is absent.
pub trait Part {
    fn bytes(&self) -> Option<&[u8]>;
}
impl Part for &str {
    fn bytes(&self) -> Option<&[u8]> {
        Some(self.as_bytes())
    }
}
impl Part for &[u8] {
    fn bytes(&self) -> Option<&[u8]> {
        Some(self)
    }
}
impl<P: Part> Part for Option<P> {
    fn bytes(&self) -> Option<&[u8]> {
        self.as_ref()?.bytes()
    }
}

impl Key {
    #[must_use]
    pub fn of<P: Part>(parts: impl IntoIterator<Item = P>) -> Self {
        let mut out = Vec::new();
        for part in parts {
            match part.bytes() {
                None => out.push(0),
                Some(b) => {
                    out.push(1);
                    out.extend((b.len() as u64).to_be_bytes());
                    out.extend(b);
                }
            }
        }
        Self(out)
    }

    /// To hash or to store.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    /// The parts, read back from the key alone.
    ///
    /// # Panics
    /// Never: only `of` makes a key, and it writes each length.
    #[must_use]
    pub fn parts(&self) -> Vec<Option<&[u8]>> {
        let (mut out, mut rest) = (Vec::new(), self.0.as_slice());
        while let Some((mark, after)) = rest.split_first() {
            rest = after;
            out.push((*mark == 1).then(|| {
                let (len, after) = rest.split_first_chunk::<8>().expect("written by `of`");
                let len = usize::try_from(u64::from_be_bytes(*len)).expect("it was a length");
                let (part, after) = after.split_at(len);
                rest = after;
                part
            }));
        }
        out
    }
}
