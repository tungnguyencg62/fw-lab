//! Bài 2. Nhiều task dùng chung dữ liệu.
//!
//! Giống Ngày 7: `Arc<Mutex<T>>`. Điều mới: trong code async có **hai** loại Mutex.
//!
//! | Mutex                  | `.lock()`                        | Dùng khi                                         |
//! |------------------------|----------------------------------|--------------------------------------------------|
//! | `std::sync::Mutex`     | chặn thread tới khi có khóa      | Giữ khóa rất ngắn, **không** có `.await` lúc giữ |
//! | `tokio::sync::Mutex`   | `.lock().await`: nhường task khác | Bắt buộc phải giữ khóa **qua** một `.await`      |
//!
//! Quy tắc thực tế: dùng `std::sync::Mutex`, và sắp xếp code để không bao giờ giữ khóa qua
//! `.await`. Nhanh hơn, và tránh được cả loại lỗi của Ngày 7 (giữ khóa khi gọi ra ngoài).
//! Chỉ dùng Mutex của tokio khi thật sự không tránh được.
//!
//! THỨ TỰ LÀM:
//!   1. `count_with_tasks`: cargo test count_with_tasks
//!   2. `record_visit`: cargo test record_visit
//!   3. Đọc test `holding_a_std_guard_across_await` và làm theo chỉ dẫn trong đó
//!
//!   Cuối cùng: cargo test shared

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::task::JoinSet;

/// MỤC ĐÍCH: `tasks` task cùng tăng một bộ đếm, mỗi task `per_task` lần (Ngày 7, bản async).
///
/// VIỆC CẦN LÀM:
///   1. `let counter = Arc::new(Mutex::new(0u64));` (`std::sync::Mutex`)
///   2. `let mut set = JoinSet::new();`
///   3. Lặp `tasks` lần: `let c = Arc::clone(&counter);` rồi
///      `set.spawn(async move { for _ in 0..per_task { *c.lock().unwrap() += 1; } });`
///      (`async move { ... }`: một khối async, lấy luôn `c`, giống `move ||` của thread.)
///   4. Chờ hết: `while let Some(r) = set.join_next().await { r.unwrap(); }`
///   5. Trả `*counter.lock().unwrap()`.
///
/// TEST: `count_with_tasks_loses_nothing`
pub async fn count_with_tasks(tasks: usize, per_task: u64) -> u64 {
    let counter = Arc::new(Mutex::new(0u64));
    let mut set = JoinSet::new();

    for _ in 0..tasks {
        let c = Arc::clone(&counter);
        set.spawn(async move {
            for _ in 0..per_task {
                *c.lock().unwrap() += 1;
            }
        });
    }

    while let Some(r) = set.join_next().await {
        r.unwrap();
    }
    *counter.lock().unwrap()
}

/// "Database" chậm: ghi một lượt truy cập mất 10 ms. ĐÃ VIẾT SẴN.
async fn slow_write(route: &str) -> String {
    tokio::time::sleep(Duration::from_millis(10)).await;
    route.to_string()
}

/// Bộ đếm lượt truy cập của từng route, dùng chung cho mọi request.
pub type Visits = Arc<Mutex<HashMap<String, u64>>>;

/// MỤC ĐÍCH: ghi một lượt truy cập: gọi "database" chậm, rồi tăng bộ đếm của route.
///
/// VIỆC CẦN LÀM (đúng thứ tự này):
///   1. `let key = slow_write(route).await;`  (**chưa** giữ khóa trong lúc chờ)
///   2. Khóa, tăng bộ đếm, khóa được mở ngay khi hết câu lệnh:
///      `*visits.lock().unwrap().entry(key).or_insert(0) += 1;`
///
/// Không có `.await` nào trong lúc giữ khóa, nên `std::sync::Mutex` là đủ.
///
/// TEST: `record_visit_from_many_tasks`
pub async fn record_visit(visits: &Visits, route: &str) {
    let key = slow_write(route).await;
    *visits.lock().unwrap().entry(key).or_insert(0) += 1;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn count_with_tasks_loses_nothing() {
        assert_eq!(count_with_tasks(1000, 100).await, 100_000);
        assert_eq!(count_with_tasks(0, 5).await, 0);
    }

    #[tokio::test(start_paused = true)]
    async fn record_visit_from_many_tasks() {
        let visits: Visits = Arc::default();
        let start = tokio::time::Instant::now();
        let mut set = JoinSet::new();
        for i in 0..100 {
            let v = Arc::clone(&visits);
            let route = if i % 4 == 0 { "/v1/me" } else { "/v1/notes" };
            set.spawn(async move { record_visit(&v, route).await });
        }
        while let Some(r) = set.join_next().await {
            r.unwrap();
        }
        let map = visits.lock().unwrap();
        assert_eq!(map.get("/v1/notes"), Some(&75));
        assert_eq!(map.get("/v1/me"), Some(&25));
        // 100 lần ghi, mỗi lần 10 ms, chờ CÙNG LÚC: tổng 10 ms, không phải 1 giây.
        // Nếu giữ khóa trong lúc chờ, các lần ghi phải xếp hàng: 1 giây.
        assert_eq!(start.elapsed(), Duration::from_millis(10));
    }

    #[tokio::test]
    async fn holding_a_std_guard_across_await() {
        // Bài đọc. Bỏ `//` ở 5 dòng dưới rồi chạy `cargo test shared`.
        // Compiler từ chối: guard của `std::sync::Mutex` không được đưa sang thread khác
        // (`MutexGuard` không có `Send`), mà task của tokio có thể đổi thread ở mỗi `.await`.
        // Ghi thông báo lỗi chính vào BAO_CAO.md, rồi để lại `//`.
        //
        // let visits: Visits = Arc::default();
        // tokio::spawn(async move {
        //     let mut guard = visits.lock().unwrap();
        //     let key = slow_write("/x").await;
        //     *guard.entry(key).or_insert(0) += 1;
        // });
    }
}
