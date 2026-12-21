//! Bài 2. Đề: `DE_BAI.md`, Bài 2. Không sửa chữ ký của các mục `pub`.
//! Được thêm field, struct, hàm riêng tư tùy ý.
use std::collections::HashMap;
use std::hash::Hash;
use std::time::{Duration, Instant};

pub trait Clock {
    fn now(&self) -> Instant;
}

pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> Instant {
        Instant::now()
    }
}

struct CacheEntry<V> {
    value: V,
    expires_at: Instant,
}

pub struct Cache<K, V, C> {
    ttl: Duration,
    clock: C,
    entries: HashMap<K, CacheEntry<V>>,
}

impl<K: Eq + Hash, V, C: Clock> Cache<K, V, C> {
    pub fn new(ttl: Duration, clock: C) -> Self {
        Self {
            ttl,
            clock,
            entries: HashMap::new(),
        }
    }

    pub fn insert(&mut self, k: K, v: V) {
        let now = self.clock.now();
        let expires_at = now + self.ttl;
        self.entries.insert(
            k,
            CacheEntry {
                value: v,
                expires_at,
            },
        );
    }

    pub fn get(&self, k: &K) -> Option<&V> {
        let now = self.clock.now();
        self.entries
            .get(k)
            .filter(|entry| entry.expires_at > now)
            .map(|entry| &entry.value)
    }

    pub fn remove(&mut self, k: &K) -> Option<V> {
        self.entries.remove(k).map(|entry| entry.value)
    }

    pub fn purge_expired(&mut self) -> usize {
        let now = self.clock.now();
        let before = self.entries.len();
        self.entries.retain(|_, entry| entry.expires_at > now);
        before - self.entries.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone)]
    struct MockClock {
        current_time: std::rc::Rc<std::cell::RefCell<Instant>>,
    }

    impl Clock for MockClock {
        fn now(&self) -> Instant {
            *self.current_time.borrow()
        }
    }

    impl MockClock {
        fn advance(&self, duration: Duration) {
            let mut time = self.current_time.borrow_mut();
            *time += duration;
        }
    }

    #[test]
    fn test_insert_and_get_immediately() {
        let start = Instant::now();
        let clock = MockClock {
            current_time: std::rc::Rc::new(std::cell::RefCell::new(start)),
        };
        let mut cache: Cache<u64, &str, _> = Cache::new(Duration::from_secs(10), clock);

        cache.insert(1, "hello");
        assert_eq!(cache.get(&1), Some(&"hello"));
    }

    #[test]
    fn test_expiration_boundary() {
        let start = Instant::now();
        let clock = MockClock {
            current_time: std::rc::Rc::new(std::cell::RefCell::new(start)),
        };
        let ttl = Duration::from_millis(100);
        let mut cache: Cache<u64, &str, _> = Cache::new(ttl, clock.clone());

        cache.insert(1, "expiring_soon");

        clock.advance(Duration::from_millis(99));
        assert_eq!(cache.get(&1), Some(&"expiring_soon"));

        clock.advance(Duration::from_millis(1));
        assert_eq!(cache.get(&1), None);
    }

    #[test]
    fn test_insert_refreshes_ttl() {
        let start = Instant::now();
        let clock = MockClock {
            current_time: std::rc::Rc::new(std::cell::RefCell::new(start)),
        };
        let ttl = Duration::from_millis(100);
        let mut cache: Cache<u64, &str, _> = Cache::new(ttl, clock.clone());

        cache.insert(1, "first");
        clock.advance(Duration::from_millis(90));

        cache.insert(1, "refreshed");

        clock.advance(Duration::from_millis(50));
        assert_eq!(cache.get(&1), Some(&"refreshed"));
    }

    #[test]
    fn test_purge_expired() {
        let start = Instant::now();
        let clock = MockClock {
            current_time: std::rc::Rc::new(std::cell::RefCell::new(start)),
        };
        let ttl = Duration::from_millis(100);
        let mut cache: Cache<u64, &str, _> = Cache::new(ttl, clock.clone());

        cache.insert(1, "keep");

        clock.advance(Duration::from_millis(50));

        cache.insert(2, "remove_me");

        clock.advance(Duration::from_millis(60));

        let removed_count = cache.purge_expired();

        assert_eq!(removed_count, 1);
        assert_eq!(cache.get(&1), None);
        assert_eq!(cache.get(&2), Some(&"remove_me"));
    }

    #[test]
    fn test_with_string_key() {
        let start = Instant::now();
        let clock = MockClock {
            current_time: std::rc::Rc::new(std::cell::RefCell::new(start)),
        };
        let mut cache: Cache<String, i32, _> = Cache::new(Duration::from_secs(60), clock);

        cache.insert("user_1".to_string(), 42);
        assert_eq!(cache.get(&"user_1".to_string()), Some(&42));
    }
}
