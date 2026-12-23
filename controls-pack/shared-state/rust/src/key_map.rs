//! `[R:a-hash-map-has-no-order]`: a hash map that can be asked and cannot be walked. Its only walk is
//! in the order of the keys.
//!
//! ```
//! use house_types::key_map::KeyMap;
//! let mut m = KeyMap::new();
//! m.insert("b", 2);
//! m.insert("a", 1);
//! assert_eq!(m.get("a"), Some(&1));
//! assert_eq!(m.sorted(), [(&"a", &1), (&"b", &2)]);
//! ```
#![expect(
    clippy::disallowed_types,
    reason = "the one place that holds a hash map"
)]
use std::{borrow::Borrow, collections::HashMap, hash::Hash};

pub struct KeyMap<K, V>(HashMap<K, V>);

impl<K: Eq + Hash, V> Default for KeyMap<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Eq + Hash, V> KeyMap<K, V> {
    #[must_use]
    pub fn new() -> Self {
        Self(HashMap::new())
    }

    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        self.0.insert(key, value)
    }

    pub fn get<Q: Eq + Hash + ?Sized>(&self, key: &Q) -> Option<&V>
    where
        K: Borrow<Q>,
    {
        self.0.get(key)
    }

    pub fn remove<Q: Eq + Hash + ?Sized>(&mut self, key: &Q) -> Option<V>
    where
        K: Borrow<Q>,
    {
        self.0.remove(key)
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.0.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    #[must_use]
    pub fn sorted(&self) -> Vec<(&K, &V)>
    where
        K: Ord,
    {
        let mut all: Vec<_> = self.0.iter().collect();
        all.sort_by(|a, b| a.0.cmp(b.0));
        all
    }
}
