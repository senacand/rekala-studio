// SPDX-License-Identifier: MPL-2.0
//! Residency covers reusable GPU assets per renderer. Active frame buffers,
//! preview frames, CPU assets and the video decoder have separate lifetimes.
use std::{borrow::Borrow, collections::HashMap, hash::Hash};
use wgpu::Texture;

pub(super) const MIB: u64 = 1 << 20;
pub(super) const SURFACES: u64 = 768 * MIB;
pub(super) const MODELS: u64 = 1152 * MIB;
pub(super) const TYPE: u64 = 128 * MIB;
pub const BUDGET: u64 = SURFACES + MODELS + TYPE;

struct Entry<V> {
    value: V,
    used: u64,
    bytes: u64,
}

/// A few hundred entries at most. The eviction scan happens on upload only.
/// A resident hit does not allocate, clone a key, or touch the GPU queue.
pub(super) struct Cache<K, V> {
    items: HashMap<K, Entry<V>>,
    clock: u64,
    max_size: u64,
    capacity: usize,
    pub(super) bytes: u64,
    pub(super) evictions: u64,
}
impl<K: Eq + Hash, V> Cache<K, V> {
    pub(super) fn new(max_size: u64, capacity: usize) -> Self {
        Self {
            items: HashMap::new(),
            clock: 0,
            max_size,
            capacity,
            bytes: 0,
            evictions: 0,
        }
    }
    pub(super) fn len(&self) -> usize {
        self.items.len()
    }
    pub(super) fn clear(&mut self) {
        self.items.clear();
        self.bytes = 0;
    }
    pub(super) fn get<Q: Hash + Eq + ?Sized>(&mut self, key: &Q) -> Option<&V>
    where
        K: Borrow<Q>,
    {
        let item = self.items.get_mut(key)?;
        self.clock = self.clock.saturating_add(1);
        item.used = self.clock;
        Some(&item.value)
    }
    /// Returns false if the resource is larger than the cache. It can still be
    /// used for this frame, without displacing the whole working set.
    pub(super) fn insert(&mut self, key: K, value: V, bytes: u64) -> bool {
        if let Some(old) = self.items.remove(&key) {
            self.bytes = self.bytes.saturating_sub(old.bytes);
        }
        if bytes > self.max_size || self.capacity == 0 {
            return false;
        }
        while self.items.len() >= self.capacity || self.bytes > self.max_size - bytes {
            let Some(used) = self.items.values().map(|entry| entry.used).min() else {
                break;
            };
            self.items.retain(|_, entry| {
                if entry.used != used {
                    return true;
                }
                self.bytes = self.bytes.saturating_sub(entry.bytes);
                self.evictions = self.evictions.saturating_add(1);
                false
            });
        }
        self.clock = self.clock.saturating_add(1);
        self.bytes += bytes;
        self.items.insert(
            key,
            Entry {
                value,
                used: self.clock,
                bytes,
            },
        );
        true
    }
}
pub(super) fn texture_bytes(tex: &Texture) -> u64 {
    // Our uploads are uncompressed. The count includes generated mip levels
    // and is independent of the size of the input PNG or video on disk.
    let bpp = u64::from(tex.format().block_copy_size(None).unwrap_or(4));
    let mut w = u64::from(tex.width());
    let mut h = u64::from(tex.height());
    let mut pixels = 0;
    for _ in 0..tex.mip_level_count() {
        pixels += w * h;
        w = (w / 2).max(1);
        h = (h / 2).max(1);
    }
    pixels * bpp * u64::from(tex.depth_or_array_layers())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn budget_evicts_only_the_oldest_assets() {
        let mut c = Cache::new(87, 4);
        assert!(c.insert("piano".to_owned(), 1, 40));
        assert!(c.insert("room".to_owned(), 2, 30));
        assert_eq!(c.get("piano"), Some(&1));
        assert!(c.insert("flower".to_owned(), 3, 42));
        assert_eq!(c.bytes, 82);
        assert_eq!(c.evictions, 1);
        assert!(c.get("room").is_none());
        assert!(!c.insert("sky".to_owned(), 4, 88));
        assert_eq!(c.get("piano"), Some(&1));
        assert_eq!(c.bytes, 82);
        assert_eq!(c.len(), 2);
        assert!(c.insert("flower".to_owned(), 5, 12));
        assert_eq!(c.bytes, 52);
        c.clear();
        assert_eq!(c.bytes, 0);
    }
    #[test]
    fn metadata_slots_are_bounded() {
        let mut c = Cache::new(0, 2);
        for i in 0..5 {
            assert!(c.insert(i, i, 0));
        }
        assert_eq!((c.evictions, c.bytes, c.len()), (3, 0, 2));
        assert_eq!(c.get(&4), Some(&4));
        assert_eq!(c.get(&3), Some(&3));
    }
}
