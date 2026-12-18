//! Bài 2. Circuit breaker ("cầu dao").
//!
//! VẤN ĐỀ: app gọi Redis cho mỗi request, mỗi lần chờ tối đa 500 ms. Redis chết thì
//! **mọi** request đều chờ đủ 500 ms rồi mới lỗi: server chậm hẳn, request dồn lại.
//! Cầu dao giải quyết việc này: lỗi liên tiếp đủ nhiều thì "ngắt", các request sau
//! **không gọi Redis nữa** mà biết ngay là lỗi. Sau một lúc, cho **một** request thử lại;
//! thử được thì "đóng" lại như cũ.
//!
//! Framework có đúng thứ này: `rust-backend-framework/crates/kernel/src/breaker.rs`,
//! dùng cho Redis (`docs/Phase_4.5.md` mục 3) và FCM (Phase 9).
//! **Chưa mở file đó.** Viết xong rồi so sánh (bước cuối của ngày).
//!
//! Ba trạng thái:
//!
//! ```text
//!              lỗi liên tiếp đủ `threshold` lần
//!   Closed ─────────────────────────────────────────▶ Open { until_ms }
//!     ▲                                                 │
//!     │ lần thử thành công                              │ hết thời gian chờ (now_ms >= until_ms):
//!     │                                                 │ cho MỘT request đi thử
//!     └──────────────── HalfOpen ◀──────────────────────┘
//!                          │
//!                          └── lần thử lỗi ──▶ Open { until_ms = now + cooldown } (chờ lại từ đầu)
//! ```
//!
//! Thời gian được **truyền vào** (`now_ms`), không tự đọc đồng hồ: đúng bài học Ngày 5,
//! nên test không cần chờ. Framework cũng làm như vậy.
//!
//! THỨ TỰ LÀM:
//!   1. `new`, `state`: cargo test starts_closed
//!   2. `on_failure`, `on_success` khi đang Closed, và `allow` khi Closed/Open:
//!      cargo test -- opens_after rejects_while a_success_resets
//!   3. phần HalfOpen của `allow`, `on_success`, `on_failure`: cargo test probe
//!
//!   Cuối cùng: cargo test breaker

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    /// Bình thường: mọi request được đi. `failures`: số lỗi **liên tiếp** hiện tại.
    Closed { failures: u32 },
    /// Đã ngắt: từ chối mọi request tới thời điểm `until_ms`.
    Open { until_ms: u64 },
    /// Đang có **một** request đi thử; các request khác bị từ chối cho tới khi nó xong.
    HalfOpen,
}

#[derive(Debug)]
pub struct Breaker {
    state: State,
    threshold: u32,
    cooldown_ms: u64,
}

impl Breaker {
    /// MỤC ĐÍCH: tạo cầu dao ở trạng thái `Closed { failures: 0 }`.
    ///
    /// VIỆC CẦN LÀM:
    ///   1. `threshold == 0` thì coi như 1 (ngắt ngay ở lỗi đầu tiên).
    ///   2. Trả `Self { state: State::Closed { failures: 0 }, threshold, cooldown_ms }`.
    ///
    /// TEST: `starts_closed_and_allows_requests`
    pub fn new(threshold: u32, cooldown_ms: u64) -> Self {
        Self {
            state: State::Closed { failures: 0 },
            threshold: threshold.max(1),
            cooldown_ms,
        }
    }

    /// VIỆC CẦN LÀM: trả `self.state` (kiểu `State` có `Copy`, nên trả thẳng được).
    pub fn state(&self) -> State {
        self.state
    }

    /// MỤC ĐÍCH: hỏi "request này có được đi không?". Gọi **trước** mỗi lần gọi ra ngoài.
    ///
    /// VIỆC CẦN LÀM: `match self.state`:
    ///   - `Closed { .. }` → `true`.
    ///   - `Open { until_ms }`:
    ///       - nếu `now_ms < until_ms` → `false` (vẫn đang chờ).
    ///       - ngược lại (đã hết thời gian chờ) → chuyển `self.state = State::HalfOpen`
    ///         và trả `true`: request này chính là lần thử.
    ///   - `HalfOpen` → `false` (đã có một request đang thử, những request khác chờ).
    ///
    /// TEST: `starts_closed_and_allows_requests`, `rejects_while_open`,
    ///       `lets_exactly_one_probe_through_after_the_cooldown`
    pub fn allow(&mut self, now_ms: u64) -> bool {
        match self.state {
            State::Closed { .. } => true,
            State::Open { until_ms } => {
                if now_ms < until_ms {
                    false
                } else {
                    self.state = State::HalfOpen;
                    true
                }
            }
            State::HalfOpen => false,
        }
    }

    /// MỤC ĐÍCH: báo "lần gọi vừa rồi thành công".
    ///
    /// VIỆC CẦN LÀM: ở **mọi** trạng thái, chuyển về `Closed { failures: 0 }`.
    ///   - Đang Closed: lỗi phải **liên tiếp** mới tính, nên một lần thành công đếm lại từ 0.
    ///   - Đang HalfOpen: lần thử đã thành công, dịch vụ sống lại: đóng cầu dao.
    ///
    /// TEST: `a_success_resets_the_failure_count`, `a_successful_probe_closes`
    pub fn on_success(&mut self) {
        self.state = State::Closed { failures: 0 };
    }

    /// MỤC ĐÍCH: báo "lần gọi vừa rồi lỗi" (lúc `now_ms`).
    ///
    /// VIỆC CẦN LÀM: `match self.state`:
    ///   - `Closed { failures }`:
    ///       - tính `let failures = failures + 1;`
    ///       - nếu `failures >= self.threshold` → `Open { until_ms: now_ms + self.cooldown_ms }`
    ///       - ngược lại → `Closed { failures }` (ghi số mới).
    ///   - `HalfOpen` → lần thử lỗi: `Open { until_ms: now_ms + self.cooldown_ms }` (chờ lại từ đầu).
    ///   - `Open { .. }` → **không đổi gì**. Đây là lỗi "đến muộn" của một request bắt đầu
    ///     trước lúc ngắt; không được kéo dài thời gian chờ.
    ///
    /// TEST: `opens_after_threshold_consecutive_failures`, `a_failed_probe_reopens_with_a_new_cooldown`,
    ///       `a_late_failure_while_open_changes_nothing`
    pub fn on_failure(&mut self, now_ms: u64) {
        match self.state {
            State::Closed { failures } => {
                let failures = failures + 1;
                if failures >= self.threshold {
                    self.state = State::Open {
                        until_ms: now_ms + self.cooldown_ms,
                    };
                } else {
                    self.state = State::Closed { failures };
                }
            }
            State::Open { .. } => {}
            State::HalfOpen => {
                self.state = State::Open {
                    until_ms: now_ms + self.cooldown_ms,
                };
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const COOLDOWN: u64 = 1_000;

    /// Cầu dao ngắt sau 3 lỗi liên tiếp, chờ 1 giây.
    fn breaker() -> Breaker {
        Breaker::new(3, COOLDOWN)
    }

    /// Làm cầu dao ngắt ở thời điểm `at`.
    fn open_at(b: &mut Breaker, at: u64) {
        for _ in 0..3 {
            b.on_failure(at);
        }
        assert_eq!(
            b.state(),
            State::Open {
                until_ms: at + COOLDOWN
            }
        );
    }

    #[test]
    fn starts_closed_and_allows_requests() {
        let mut b = breaker();
        assert_eq!(b.state(), State::Closed { failures: 0 });
        assert!(b.allow(0));
        assert!(b.allow(1));
    }

    #[test]
    fn opens_after_threshold_consecutive_failures() {
        let mut b = breaker();
        b.on_failure(10);
        b.on_failure(20);
        assert_eq!(b.state(), State::Closed { failures: 2 });
        b.on_failure(30);
        assert_eq!(
            b.state(),
            State::Open {
                until_ms: 30 + COOLDOWN
            }
        );
    }

    #[test]
    fn a_success_resets_the_failure_count() {
        let mut b = breaker();
        b.on_failure(10);
        b.on_failure(20);
        b.on_success();
        b.on_failure(30);
        b.on_failure(40);
        // 4 lỗi tổng cộng nhưng không có 3 lỗi LIÊN TIẾP: chưa ngắt.
        assert_eq!(b.state(), State::Closed { failures: 2 });
    }

    #[test]
    fn rejects_while_open() {
        let mut b = breaker();
        open_at(&mut b, 100);
        assert!(!b.allow(100));
        assert!(!b.allow(100 + COOLDOWN - 1));
        assert_eq!(
            b.state(),
            State::Open {
                until_ms: 100 + COOLDOWN
            }
        );
    }

    #[test]
    fn lets_exactly_one_probe_through_after_the_cooldown() {
        let mut b = breaker();
        open_at(&mut b, 100);
        assert!(
            b.allow(100 + COOLDOWN),
            "hết thời gian chờ: một request được thử"
        );
        assert_eq!(b.state(), State::HalfOpen);
        assert!(
            !b.allow(100 + COOLDOWN),
            "đang thử: request thứ hai bị từ chối"
        );
        assert!(
            !b.allow(100 + COOLDOWN + 5_000),
            "vẫn đang thử: dù đã rất lâu"
        );
    }

    #[test]
    fn a_successful_probe_closes() {
        let mut b = breaker();
        open_at(&mut b, 100);
        assert!(b.allow(2_000));
        b.on_success();
        assert_eq!(b.state(), State::Closed { failures: 0 });
        assert!(b.allow(2_001));
    }

    #[test]
    fn a_failed_probe_reopens_with_a_new_cooldown() {
        let mut b = breaker();
        open_at(&mut b, 100);
        assert!(b.allow(2_000));
        b.on_failure(2_000);
        assert_eq!(
            b.state(),
            State::Open {
                until_ms: 2_000 + COOLDOWN
            }
        );
        assert!(!b.allow(2_500));
    }

    #[test]
    fn a_late_failure_while_open_changes_nothing() {
        let mut b = breaker();
        open_at(&mut b, 100);
        b.on_failure(900);
        assert_eq!(
            b.state(),
            State::Open {
                until_ms: 100 + COOLDOWN
            }
        );
    }

    #[test]
    fn a_threshold_of_zero_opens_at_the_first_failure() {
        let mut b = Breaker::new(0, COOLDOWN);
        b.on_failure(5);
        assert_eq!(
            b.state(),
            State::Open {
                until_ms: 5 + COOLDOWN
            }
        );
    }
}
