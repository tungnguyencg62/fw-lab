//! Bài 2. `AbortOnDrop`: task con dừng theo khi task cha bị hủy.
//!
//! Trong framework, mỗi job có **hai** task lồng nhau:
//!
//! ```text
//! task "supervise" (trong JoinSet của worker)
//!   └── task chạy job (tokio::spawn bên trong supervise), chờ bằng timeout(..., run)
//! ```
//!
//! Khi tắt mà hết ân hạn, worker gọi `tasks.shutdown()`: hủy các task **supervise**. Nhưng
//! Ngày 13 đã biết: hủy một task (hay bỏ `JoinHandle`) **không** hủy task con nó đã tạo.
//! Task chạy job vẫn chạy ngầm, trong khi worker đã trả job đó lại hàng đợi → job chạy hai lần.
//!
//! Cách chữa: một struct nhỏ giữ `AbortHandle` của task con, và cài trait `Drop` để gọi
//! `abort()`. Task cha bị hủy thì mọi biến của nó bị hủy (drop), kể cả struct này → task con
//! bị dừng. Đây là mẫu "dọn dẹp khi bị hủy" (RAII) rất hay gặp trong Rust.
//!
//! VỀ TRAIT `Drop`: `impl Drop for X { fn drop(&mut self) { ... } }`. Rust tự gọi `drop` khi
//! giá trị ra khỏi phạm vi, khi bị `drop(x)`, hoặc khi future chứa nó bị hủy. Bạn không bao
//! giờ tự gọi `x.drop()`.
//!
//! THỨ TỰ LÀM:
//!   1. `impl Drop for AbortOnDrop`: cargo test dropping_the_guard
//!   2. `supervise`: cargo test -- cancelling_the_supervisor finishing
//!
//!   Cuối cùng: cargo test abort_on_drop

use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::task::AbortHandle;

/// Id các job đã chạy tới cuối (như `Log` của Ngày 13).
pub type Log = Arc<Mutex<Vec<u64>>>;

/// Job giả: chạy `ms` mili giây rồi ghi id vào `log`. ĐÃ VIẾT SẴN.
pub async fn job(id: u64, ms: u64, log: Log) {
    tokio::time::sleep(Duration::from_millis(ms)).await;
    log.lock().unwrap().push(id);
}

/// Giữ `AbortHandle` của một task; bị hủy thì dừng task đó.
pub struct AbortOnDrop(pub AbortHandle);

// VIỆC CẦN LÀM 1: cài `Drop` cho `AbortOnDrop`. Thân hàm một dòng: `self.0.abort();`
//
//   impl Drop for AbortOnDrop {
//       fn drop(&mut self) {
//           ...
//       }
//   }
//
// TEST: `dropping_the_guard_aborts_the_task`

impl Drop for AbortOnDrop {
    fn drop(&mut self) {
        self.0.abort();
    }
}

/// MỤC ĐÍCH: phiên bản thu nhỏ của `supervise` trong framework: chạy job trong task con,
/// chờ tối đa `limit`, và bảo đảm task con dừng nếu `supervise` bị hủy giữa chừng.
///
/// VIỆC CẦN LÀM:
///   1. `let run = tokio::spawn(job(id, ms, log));`
///   2. `let _abort = AbortOnDrop(run.abort_handle());`
///      Đặt tên `_abort` (có `_` ở đầu nhưng **có tên**): biến sống tới cuối hàm.
///      Viết `let _ = AbortOnDrop(...)` thì giá trị bị hủy **ngay lập tức**, task con bị
///      dừng luôn. Hai cách viết trông gần giống nhau nhưng nghĩa khác hẳn.
///   3. `tokio::time::timeout(limit, run).await.is_ok_and(|r| r.is_ok())` → `true` nếu job xong.
///
/// TEST: `cancelling_the_supervisor_stops_the_job`, `finishing_normally_keeps_the_result`
pub async fn supervise(id: u64, ms: u64, limit: Duration, log: Log) -> bool {
    let run = tokio::spawn(job(id, ms, log));
    let _abort = AbortOnDrop(run.abort_handle());
    tokio::time::timeout(limit, run)
        .await
        .is_ok_and(|r| r.is_ok())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::time::sleep;

    #[tokio::test(start_paused = true)]
    async fn dropping_the_guard_aborts_the_task() {
        let log = Log::default();
        let handle = tokio::spawn(job(1, 100, log.clone()));
        let guard = AbortOnDrop(handle.abort_handle());
        drop(guard);
        sleep(Duration::from_secs(1)).await;
        assert!(
            log.lock().unwrap().is_empty(),
            "task vẫn chạy sau khi guard bị hủy"
        );
        assert!(handle.await.unwrap_err().is_cancelled());
    }

    #[tokio::test(start_paused = true)]
    async fn finishing_normally_keeps_the_result() {
        let log = Log::default();
        assert!(supervise(1, 100, Duration::from_secs(1), log.clone()).await);
        assert_eq!(*log.lock().unwrap(), vec![1]);
        assert!(!supervise(2, 5_000, Duration::from_secs(1), log.clone()).await);
    }

    #[tokio::test(start_paused = true)]
    async fn cancelling_the_supervisor_stops_the_job() {
        let log = Log::default();
        // Giống worker khi hết ân hạn: hủy task supervise ở 50 ms (job cần 100 ms).
        let supervisor = tokio::spawn(supervise(1, 100, Duration::from_secs(1), log.clone()));
        sleep(Duration::from_millis(50)).await;
        supervisor.abort();
        sleep(Duration::from_secs(1)).await;
        assert!(
            log.lock().unwrap().is_empty(),
            "supervise đã bị hủy nhưng job vẫn chạy tới cuối"
        );
    }
}
