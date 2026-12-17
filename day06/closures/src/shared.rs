//! Bài 3. Nhiều chỗ cùng giữ, cùng sửa một dữ liệu.
//!
//! Luật của Ngày 3: một dữ liệu có **một** chủ sở hữu, và chỉ sửa được qua `&mut`.
//! Nhưng một server có nhiều handler cùng ghi vào **một** bộ đếm thống kê. Rust có
//! các "con trỏ thông minh" cho việc này:
//!
//! | Kiểu          | Giải quyết việc gì                                             |
//! |---------------|----------------------------------------------------------------|
//! | `Rc<T>`       | Nhiều chủ sở hữu cùng một `T`. `Rc::clone(&x)` chỉ tăng bộ đếm, **không** chép `T`. `T` bị hủy khi chủ cuối cùng bị hủy |
//! | `RefCell<T>`  | Sửa `T` khi chỉ có `&` (không có `&mut`): `.borrow()` để đọc, `.borrow_mut()` để sửa. Luật mượn được kiểm tra **lúc chạy**: sai thì panic |
//! | `Cell<T>`     | Như `RefCell` nhưng cho kiểu nhỏ chép được (`u64`, `Instant`...): `.get()`, `.set(v)`. Không bao giờ panic |
//!
//! `Rc<RefCell<T>>` = nhiều chủ cùng giữ **và** cùng sửa được.
//!
//! Trong server thật, các request chạy trên **nhiều thread**, nên dùng bản an toàn
//! cho thread: `Arc` thay `Rc`, `Mutex` thay `RefCell`. Ngày 11 sẽ học. Hôm nay dùng
//! `Rc`/`RefCell` cho dễ, cách nghĩ giống hệt. Axum dùng đúng mẫu này cho `State`.
//!
//! THỨ TỰ LÀM:
//!   1. `Stats::new`, `Handler::new`, `Handler::handle`, `hits`   → cargo test shared::tests::handlers
//!   2. `SharedClock`                                           → cargo test shared::tests::clock
//!
//!   Cuối cùng: cargo test shared

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::time::{Duration, Instant};

/// Số request đã nhận theo từng route.
#[derive(Debug, Default)]
pub struct Stats {
    pub hits: HashMap<String, u64>,
}

/// Bộ đếm dùng chung. Đặt tên kiểu cho đỡ viết dài.
pub type SharedStats = Rc<RefCell<Stats>>;

impl Stats {
    /// MỤC ĐÍCH: tạo một bộ đếm rỗng, bọc sẵn để dùng chung.
    ///
    /// VIỆC CẦN LÀM: trả `Rc::new(RefCell::new(...))` của một `Stats` rỗng.
    ///   (`Stats::default()` cho ra một `Stats` rỗng, vì có `#[derive(Default)]`.)
    ///
    /// TEST: mọi test `handlers_...`
    pub fn new_shared() -> SharedStats {
        Rc::new(RefCell::new(Stats::default()))
    }
}

/// Một "handler" phục vụ một route và ghi vào bộ đếm dùng chung.
#[derive(Debug)]
pub struct Handler {
    pub route: String,
    stats: SharedStats,
}

impl Handler {
    /// MỤC ĐÍCH: tạo handler cho `route`, dùng chung bộ đếm `stats`.
    ///
    /// VIỆC CẦN LÀM:
    ///   1. Lưu `route` (chuyển `&str` thành `String`).
    ///   2. Lưu **một bản `Rc` mới** của `stats` bằng `Rc::clone(stats)`.
    ///      Không phải chép `Stats`: hai handler phải thấy **cùng một** bộ đếm.
    ///
    /// TEST: `handlers_share_one_counter`
    pub fn new(route: &str, stats: &SharedStats) -> Self {
        Self {
            route: route.to_string(),
            stats: Rc::clone(stats),
        }
    }

    /// MỤC ĐÍCH: "nhận một request": tăng số lần của route này lên 1.
    ///
    /// VIỆC CẦN LÀM:
    ///   1. Lấy quyền sửa bộ đếm: `self.stats.borrow_mut()`.
    ///   2. Cộng 1 vào `hits` ứng với khóa `self.route` (chưa có thì bắt đầu từ 0).
    ///
    /// CHÚ Ý: method nhận `&self` (không phải `&mut self`) mà vẫn sửa được bộ đếm.
    ///   Đó chính là việc `RefCell` cho phép.
    ///
    /// TEST: `handlers_share_one_counter`
    /// GỢI Ý API: `*self.stats.borrow_mut().hits.entry(self.route.clone()).or_insert(0) += 1;`
    ///   (`.clone()` ở đây cần thiết: khóa của map là `String` riêng của map.)
    pub fn handle(&self) {
        *self
            .stats
            .borrow_mut()
            .hits
            .entry(self.route.clone())
            .or_insert(0) += 1;
    }
}

/// MỤC ĐÍCH: đọc số lần của một route; chưa có thì 0.
///
/// VIỆC CẦN LÀM: `stats.borrow()` để đọc, rồi `.hits.get(route)`; không có thì 0.
///
/// TEST: `handlers_share_one_counter`
/// GỢI Ý API: `.get(route).copied().unwrap_or(0)`
pub fn hits(stats: &SharedStats, route: &str) -> u64 {
    stats.borrow().hits.get(route).copied().unwrap_or(0)
}

/// Đồng hồ giả **dùng chung**: giải quyết chỗ bất tiện của Ngày 5.
///
/// Ngày 5, cache giữ `FakeClock` bên trong, nên test phải gọi `cache.clock_mut().advance(...)`.
/// Với `SharedClock`, test giữ một bản, cache giữ một bản (`.clone()`); cả hai trỏ tới
/// **cùng một** giờ. Test tua bản của nó, cache thấy ngay.
#[derive(Debug, Clone)]
pub struct SharedClock {
    now: Rc<Cell<Instant>>,
}

impl SharedClock {
    /// VIỆC CẦN LÀM: bắt đầu ở `Instant::now()`, bọc trong `Rc::new(Cell::new(...))`.
    /// TEST: `clock_copies_see_the_same_time`
    pub fn new() -> Self {
        Self {
            now: Rc::new(Cell::new(Instant::now())),
        }
    }

    /// VIỆC CẦN LÀM: đọc giờ hiện tại bằng `.get()`.
    pub fn now(&self) -> Instant {
        self.now.get()
    }

    /// VIỆC CẦN LÀM: đặt giờ mới = giờ hiện tại + `by`, bằng `.set(...)`.
    /// CHÚ Ý: nhận `&self`, không phải `&mut self` như `FakeClock::advance` của Ngày 5.
    pub fn advance(&self, by: Duration) {
        self.now.set(self.now.get() + by);
    }
}

impl Default for SharedClock {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handlers_share_one_counter() {
        let stats = Stats::new_shared();
        let notes = Handler::new("/v1/notes", &stats);
        let notes_again = Handler::new("/v1/notes", &stats);
        let me = Handler::new("/v1/me", &stats);

        notes.handle();
        notes_again.handle();
        me.handle();

        assert_eq!(hits(&stats, "/v1/notes"), 2);
        assert_eq!(hits(&stats, "/v1/me"), 1);
        assert_eq!(hits(&stats, "/v1/other"), 0);
        // 1 bản của test + 3 bản của 3 handler, cùng trỏ tới một Stats.
        assert_eq!(Rc::strong_count(&stats), 4);
    }

    #[test]
    fn handlers_dropped_release_their_copy() {
        let stats = Stats::new_shared();
        {
            let h = Handler::new("/v1/notes", &stats);
            h.handle();
            assert_eq!(Rc::strong_count(&stats), 2);
        } // `h` bị hủy ở đây
        assert_eq!(Rc::strong_count(&stats), 1);
        assert_eq!(hits(&stats, "/v1/notes"), 1); // dữ liệu vẫn còn: test vẫn giữ một bản
    }

    /// Bài đọc, không phải viết: RefCell kiểm tra luật mượn **lúc chạy**.
    /// Đang giữ `.borrow()` (đọc) mà gọi `handle()` (sửa) thì chương trình panic.
    /// Compiler không bắt được lỗi này; chỉ test hoặc người dùng thật mới thấy.
    #[test]
    #[should_panic(expected = "already borrowed")]
    fn reading_while_writing_panics_at_runtime() {
        let stats = Stats::new_shared();
        let h = Handler::new("/v1/notes", &stats);
        let reading = stats.borrow(); // đang đọc...
        h.handle(); // ...mà sửa: panic
        drop(reading);
    }

    #[test]
    fn clock_copies_see_the_same_time() {
        let clock = SharedClock::new();
        let held_by_cache = clock.clone();
        let start = held_by_cache.now();
        clock.advance(Duration::from_secs(61));
        assert_eq!(held_by_cache.now() - start, Duration::from_secs(61));
    }
}
