//! Collection types.

pub use alloc::collections::*;

/// A map type for use in `axstd`.
///
/// The current implementation uses a B-tree internally so that it can be
/// provided without adding another external dependency. It exposes the common
/// `HashMap` operations and is sufficient for the kernel applications that use
/// `std::collections::HashMap`.
#[derive(Clone, Debug)]
pub struct HashMap<K, V> {
    inner: alloc::collections::BTreeMap<K, V>,
}

impl<K, V> HashMap<K, V> {
    /// Creates an empty map.
    pub fn new() -> Self {
        Self {
            inner: alloc::collections::BTreeMap::new(),
        }
    }

    /// Creates an empty map with the given capacity hint.
    pub fn with_capacity(_capacity: usize) -> Self {
        Self::new()
    }
}

impl<K: Ord, V> HashMap<K, V> {
    /// Inserts a key-value pair into the map.
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        self.inner.insert(key, value)
    }

    /// Returns a reference to the value corresponding to the key.
    pub fn get(&self, key: &K) -> Option<&V> {
        self.inner.get(key)
    }

    /// Returns a mutable reference to the value corresponding to the key.
    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        self.inner.get_mut(key)
    }

    /// Removes a key from the map.
    pub fn remove(&mut self, key: &K) -> Option<V> {
        self.inner.remove(key)
    }

    /// Returns whether the map contains the given key.
    pub fn contains_key(&self, key: &K) -> bool {
        self.inner.contains_key(key)
    }

    /// Returns the number of entries in the map.
    pub fn len(&self) -> usize {
        self.inner.len()
    }

    /// Returns whether the map is empty.
    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    /// Removes all entries from the map.
    pub fn clear(&mut self) {
        self.inner.clear();
    }

    /// Returns an iterator over the entries.
    pub fn iter(&self) -> alloc::collections::btree_map::Iter<'_, K, V> {
        self.inner.iter()
    }

    /// Returns a mutable iterator over the entries.
    pub fn iter_mut(&mut self) -> alloc::collections::btree_map::IterMut<'_, K, V> {
        self.inner.iter_mut()
    }

    /// Returns an iterator over the keys.
    pub fn keys(&self) -> alloc::collections::btree_map::Keys<'_, K, V> {
        self.inner.keys()
    }

    /// Returns an iterator over the values.
    pub fn values(&self) -> alloc::collections::btree_map::Values<'_, K, V> {
        self.inner.values()
    }
}

impl<K: Ord, V> Default for HashMap<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Ord, V> IntoIterator for HashMap<K, V> {
    type Item = (K, V);
    type IntoIter = alloc::collections::btree_map::IntoIter<K, V>;

    fn into_iter(self) -> Self::IntoIter {
        self.inner.into_iter()
    }
}

impl<'a, K: Ord, V> IntoIterator for &'a HashMap<K, V> {
    type Item = (&'a K, &'a V);
    type IntoIter = alloc::collections::btree_map::Iter<'a, K, V>;

    fn into_iter(self) -> Self::IntoIter {
        self.inner.iter()
    }
}

impl<'a, K: Ord, V> IntoIterator for &'a mut HashMap<K, V> {
    type Item = (&'a K, &'a mut V);
    type IntoIter = alloc::collections::btree_map::IterMut<'a, K, V>;

    fn into_iter(self) -> Self::IntoIter {
        self.inner.iter_mut()
    }
}
