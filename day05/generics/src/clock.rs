//! Bài 1. Cache có hạn sống, làm lại từ Ngày 2.
//!
//! Ngày 2, `get` tự gọi `Instant::now()`, nên test muốn kiểm tra "hết hạn sau 60 giây"
//! thì phải chờ 60 giây thật. Cách sửa ở đây: cache không tự hỏi giờ, mà hỏi một
//! **đồng hồ** được đưa vào từ ngoài. Chạy thật thì dùng đồng hồ hệ thống; trong test
//! thì dùng đồng hồ giả, muốn "tua nhanh" bao nhiêu cũng được.
//!
//! Đây là một mẫu rất hay gặp: phần nào không kiểm soát được (giờ, mạng, số ngẫu nhiên)
//! thì đặt sau một trait, để test thay bằng bản giả. Framework làm đúng việc này với
//! thời gian ở `crates/kernel/src/breaker.rs` (truyền `now_ms` vào), và với FCM ở Phase 9
//! (trait `PushProvider`, bản giả `fake-fcm`).
//!
//! Thay mỗi `todo!()` bằng code. Không sửa phần test.
//! Chạy riêng bài này: cargo test clock

use std::collections::HashMap;
use std::hash::Hash;
use std::time::{Duration, Instant};

/// Một thứ cho biết bây giờ là mấy giờ.
pub trait Clock {
    fn now(&self) -> Instant;
}

/// Đồng hồ thật của hệ thống.
#[derive(Debug, Default, Clone, Copy)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> Instant {
        todo!()
    }
}

/// Đồng hồ giả cho test: đứng yên, chỉ chạy khi gọi `advance`.
#[derive(Debug, Clone, Copy)]
pub struct FakeClock {
    now: Instant,
}

impl FakeClock {
    /// Bắt đầu ở thời điểm hiện tại thật (giá trị cụ thể không quan trọng, chỉ cần một mốc).
    pub fn new() -> Self {
        todo!()
    }

    /// Tua đồng hồ tới trước một khoảng `by`.
    pub fn advance(&mut self, by: Duration) {
        todo!()
    }
}

impl Default for FakeClock {
    fn default() -> Self {
        Self::new()
    }
}

impl Clock for FakeClock {
    fn now(&self) -> Instant {
        todo!()
    }
}

struct Entry<V> {
    value: V,
    expires_at: Instant,
}

/// `C = SystemClock`: kiểu mặc định. Viết `Cache<String, u32>` nghĩa là
/// `Cache<String, u32, SystemClock>`; test viết `Cache<String, u32, FakeClock>`.
pub struct Cache<K, V, C = SystemClock> {
    entries: HashMap<K, Entry<V>>,
    ttl: Duration,
    clock: C,
}

/// Khối `impl` này chỉ dành cho cache dùng đồng hồ thật.
impl<K: Eq + Hash, V> Cache<K, V> {
    /// Gợi ý: gọi `Self::with_clock(...)`.
    pub fn new(ttl: Duration) -> Self {
        todo!()
    }
}

/// Khối `impl` này dành cho cache dùng **bất kỳ** đồng hồ nào.
impl<K: Eq + Hash, V, C: Clock> Cache<K, V, C> {
    pub fn with_clock(ttl: Duration, clock: C) -> Self {
        todo!()
    }

    /// Cho test tua đồng hồ của cache.
    pub fn clock_mut(&mut self) -> &mut C {
        todo!()
    }

    /// Khóa đã có thì ghi đè và tính lại hạn từ bây giờ.
    pub fn insert(&mut self, k: K, v: V) {
        todo!()
    }

    /// Hết hạn khi `now >= thời điểm thêm + ttl` (đúng bằng ttl là đã hết hạn).
    pub fn get(&self, k: &K) -> Option<&V> {
        todo!()
    }

    pub fn remove(&mut self, k: &K) -> Option<V> {
        todo!()
    }

    /// Xóa mọi phần tử đã hết hạn, trả về số phần tử đã xóa.
    pub fn purge_expired(&mut self) -> usize {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TTL: Duration = Duration::from_secs(60);

    fn cache<K: Eq + Hash, V>() -> Cache<K, V, FakeClock> {
        Cache::with_clock(TTL, FakeClock::new())
    }

    #[test]
    fn the_fake_clock_only_moves_when_told() {
        let mut clock = FakeClock::new();
        let start = clock.now();
        assert_eq!(clock.now(), start);
        clock.advance(Duration::from_secs(5));
        assert_eq!(clock.now() - start, Duration::from_secs(5));
    }

    #[test]
    fn a_fresh_value_is_returned() {
        let mut c = cache();
        c.insert("sữa".to_string(), 2);
        assert_eq!(c.get(&"sữa".to_string()), Some(&2));
        assert_eq!(c.get(&"trứng".to_string()), None);
    }

    #[test]
    fn a_value_expires_exactly_at_the_ttl() {
        let mut c = cache();
        c.insert(1u64, "một");
        c.clock_mut().advance(TTL - Duration::from_millis(1));
        assert_eq!(c.get(&1), Some(&"một"));
        c.clock_mut().advance(Duration::from_millis(1));
        assert_eq!(c.get(&1), None);
    }

    #[test]
    fn inserting_again_restarts_the_ttl() {
        let mut c = cache();
        c.insert(1u64, "cũ");
        c.clock_mut().advance(Duration::from_secs(50));
        c.insert(1, "mới");
        c.clock_mut().advance(Duration::from_secs(50)); // 100 giây sau lần đầu, 50 sau lần hai
        assert_eq!(c.get(&1), Some(&"mới"));
    }

    #[test]
    fn purge_removes_only_expired_values() {
        let mut c = cache();
        c.insert(1u64, 'a');
        c.insert(2, 'b');
        c.clock_mut().advance(Duration::from_secs(30));
        c.insert(3, 'c');
        c.clock_mut().advance(Duration::from_secs(30)); // 1 và 2 hết hạn, 3 còn 30 giây
        assert_eq!(c.purge_expired(), 2);
        assert_eq!(c.purge_expired(), 0);
        assert_eq!(c.remove(&3), Some('c'));
        assert_eq!(c.remove(&1), None);
    }

    #[test]
    fn the_real_clock_works_too() {
        // Không cần đồng hồ giả để kiểm tra trường hợp chưa hết hạn.
        let mut c: Cache<&str, u32> = Cache::new(TTL);
        c.insert("sữa", 2);
        assert_eq!(c.get(&"sữa"), Some(&2));
    }
}
