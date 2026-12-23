//! `[R:a-check-before-the-lock-is-made-again-inside]`: the only way in decides under the lock, and the
//! only way out names the entry itself and not its key.
//!
//! `make` runs under the lock of its own key only, so other keys go on.
//!
//! ```
//! use house_types::once_map::OnceMap;
//! let sessions = OnceMap::new();
//! let (v, old) = sessions.get_or_insert_with("c1", || 1);
//! assert_eq!(v, 1);
//! assert!(sessions.remove(&old));
//! let (_, _new) = sessions.get_or_insert_with("c1", || 2);  // it came back under the same name
//! assert!(!sessions.remove(&old));                          // the late cleanup changes nothing
//! assert_eq!(sessions.get(&"c1"), Some(2));
//! ```
//! There is no plain insert, and no remove by key:
//! ```compile_fail,E0599
//! # use house_types::once_map::OnceMap;
//! let m = OnceMap::new();
//! if m.get(&"k").is_none() { m.insert("k", 1); }
//! ```
//! ```compile_fail,E0308
//! # use house_types::once_map::OnceMap;
//! let m = OnceMap::new();
//! let (_v, _t) = m.get_or_insert_with("k", || 1);
//! m.remove(&"k");
//! ```
//! `make` must not ask for its own key: that thread would wait for itself.
#![expect(
    clippy::disallowed_types,
    reason = "a map from a key to its slot; nothing walks it"
)]
use crate::sync::{Arc, Mutex, lock};
use std::{collections::HashMap, convert::Infallible, hash::Hash};

type Slot<V> = Arc<Mutex<Option<V>>>;

pub struct OnceMap<K, V> {
    slots: Mutex<HashMap<K, Slot<V>>>,
}

/// One entry: this one, and not a later one with the same key.
pub struct Ticket<K, V> {
    key: K,
    slot: Slot<V>,
}

impl<K: Eq + Hash + Clone, V: Clone> Default for OnceMap<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Eq + Hash + Clone, V: Clone> OnceMap<K, V> {
    #[must_use]
    pub fn new() -> Self {
        Self {
            slots: Mutex::new(HashMap::new()),
        }
    }

    pub fn get_or_insert_with(&self, key: K, make: impl FnOnce() -> V) -> (V, Ticket<K, V>) {
        match self.get_or_try_insert_with(key, || Ok::<V, Infallible>(make())) {
            Ok(entry) => entry,
        }
    }

    /// # Errors
    /// Whatever `make` returned. The key stays free, and the next caller tries again.
    pub fn get_or_try_insert_with<E>(
        &self,
        key: K,
        make: impl FnOnce() -> Result<V, E>,
    ) -> Result<(V, Ticket<K, V>), E> {
        // clone: the map and the ticket each own the key
        let slot = Arc::clone(lock(&self.slots).entry(key.clone()).or_default());
        let mut held = lock(&slot);
        let value = match &*held {
            Some(v) => v.clone(), // the one we waited for made it
            None => held.insert(make()?).clone(),
        };
        drop(held);
        Ok((value, Ticket { key, slot }))
    }

    pub fn get(&self, key: &K) -> Option<V> {
        let slot = Arc::clone(lock(&self.slots).get(key)?);
        lock(&slot).clone()
    }

    /// `true` when this very entry was in the map.
    pub fn remove(&self, ticket: &Ticket<K, V>) -> bool {
        let mut slots = lock(&self.slots);
        let same = slots
            .get(&ticket.key)
            .is_some_and(|s| Arc::ptr_eq(s, &ticket.slot));
        if same {
            slots.remove(&ticket.key);
        }
        same
    }
}
