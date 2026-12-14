use std::{
    collections::HashMap,
    hash::Hash,
    time::{Duration, Instant},
};

struct Entry<V> {
    value: V,
    expires_at: Instant,
}
pub struct Cache<K, V> {
    entries: HashMap<K, Entry<V>>,
    ttl: Duration,
}

impl<K: Eq + Hash, V> Cache<K, V> {
    pub fn new(ttl: Duration) -> Self {
        Self {
            entries: HashMap::new(),
            ttl,
        }
    }

    pub fn insert(&mut self, k: K, v: V, now: Instant) {
        let expires_at = now + self.ttl;
        self.entries.insert(
            k,
            Entry {
                value: v,
                expires_at,
            },
        );
    }

    pub fn get_at(&self, k: &K, now: Instant) -> Option<&V> {
        self.entries.get(k).and_then(|entry: &Entry<_>| {
            if now < entry.expires_at {
                Some(&entry.value)
            } else {
                None
            }
        })
    }
    pub fn remove(&mut self, k: &K) -> Option<V> {
        self.entries.remove(k).map(|e| e.value)
    }

    pub fn purge_expired(&mut self, now: Instant) -> usize {
        let before = self.entries.len();
        self.entries.retain(|_, entry| now < entry.expires_at);
        before - self.entries.len()
    }
}
