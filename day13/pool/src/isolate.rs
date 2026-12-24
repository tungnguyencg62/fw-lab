//! Bài 1. Cách ly một job: giới hạn thời gian, và panic không lan ra ngoài.
//!
//! Hai cách một job làm hỏng cả worker:
//!   - **Treo**: job chờ một dịch vụ không trả lời. Không có giới hạn thời gian thì worker
//!     chờ theo, mãi mãi.
//!   - **Panic**: một `unwrap()` sai. Panic ngay trong task của worker thì worker chết theo.
//!
//! Cách chữa: chạy job trong **task riêng** (`tokio::spawn`). Task panic thì chỉ task đó
//! dừng; `JoinHandle` báo lại bằng `Err(JoinError)` với `is_panic() == true`. Rồi đặt giới
//! hạn thời gian lên việc chờ task đó.
//!
//! CẠM BẪY QUAN TRỌNG NHẤT CỦA NGÀY: **hủy `JoinHandle` không dừng task**. `timeout` hết
//! giờ thì chỉ ngừng *chờ*; task vẫn chạy ngầm và vẫn ghi vào database. Muốn dừng phải gọi
//! `handle.abort()`. Framework làm việc này ở `crates/jobs/src/worker.rs` (tìm `AbortHandle`).
//!
//! THỨ TỰ LÀM:
//!   1. `run_isolated`, nhánh xong và nhánh panic: cargo test -- finishes panic
//!   2. nhánh hết giờ: cargo test -- hung stops
//!
//!   Cuối cùng: cargo test isolate

use std::time::Duration;

use crate::job::{Job, Log, run_job};

/// Kết quả của một job.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Done,
    TimedOut,
    Panicked,
}

/// MỤC ĐÍCH: chạy `job` trong một task riêng, chờ tối đa `limit`.
///
/// VIỆC CẦN LÀM:
///   1. Tạo task: `let mut handle = tokio::spawn(run_job(job, log));`
///   2. Chờ có giới hạn: `match tokio::time::timeout(limit, &mut handle).await { ... }`
///      (`&mut handle`: chỉ *mượn* handle để chờ, để còn dùng handle ở bước 4.)
///   3. Ba trường hợp đầu:
///      - `Ok(Ok(()))`: task xong → `Outcome::Done`
///      - `Ok(Err(e)) if e.is_panic()`: task panic → `Outcome::Panicked`
///      - `Ok(Err(_))`: task bị hủy từ bên ngoài (không xảy ra ở bài này) → `Outcome::Panicked`
///   4. `Err(_)` (hết giờ): **dừng task** bằng `handle.abort();` rồi trả `Outcome::TimedOut`.
///
/// Viết bước 4 lần đầu **không** có `handle.abort()` (chỉ trả `TimedOut`), rồi chạy
///   `cargo test stops`. Test thất bại: job chậm đã bị báo hết giờ nhưng vẫn chạy tiếp và
///   ghi vào `log`. Trên production, đó là lỗi "job bị báo hết giờ, được chạy lại, và email
///   được gửi hai lần". Sau đó mới thêm `abort()`.
///
/// VỀ PANIC TRONG TEST: job panic sẽ in `thread '...' panicked at src/job.rs` ra màn hình,
///   kể cả khi test qua. Đó là tokio ghi lại panic của task; không phải test thất bại.
///
/// TEST: `a_quick_job_finishes`, `a_panic_stays_inside_the_job`,
///       `a_hung_job_times_out`, `a_timed_out_job_stops_for_real`
pub async fn run_isolated(job: Job, limit: Duration, log: Log) -> Outcome {
    let mut handle = tokio::spawn(run_job(job, log));

    match tokio::time::timeout(limit, &mut handle).await {
        Ok(Ok(())) => Outcome::Done,
        Ok(Err(e)) if e.is_panic() => Outcome::Panicked,
        Ok(Err(_)) => Outcome::Panicked,
        Err(_) => {
            handle.abort();
            Outcome::TimedOut
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use tokio::time::{Instant, sleep};

    const LIMIT: Duration = Duration::from_millis(500);

    fn log() -> Log {
        Arc::default()
    }

    #[tokio::test(start_paused = true)]
    async fn a_quick_job_finishes() {
        let log = log();
        let start = Instant::now();
        assert_eq!(
            run_isolated(Job::works(1, 100), LIMIT, log.clone()).await,
            Outcome::Done
        );
        assert_eq!(start.elapsed(), Duration::from_millis(100));
        assert_eq!(*log.lock().unwrap(), vec![1]);
    }

    #[tokio::test(start_paused = true)]
    async fn a_panic_stays_inside_the_job() {
        let log = log();
        assert_eq!(
            run_isolated(Job::panics(1, 10), LIMIT, log.clone()).await,
            Outcome::Panicked
        );
        // Test vẫn chạy tới đây: panic không lan ra. Job sau vẫn chạy bình thường.
        assert_eq!(
            run_isolated(Job::works(2, 10), LIMIT, log.clone()).await,
            Outcome::Done
        );
        assert_eq!(*log.lock().unwrap(), vec![2]);
    }

    #[tokio::test(start_paused = true)]
    async fn a_hung_job_times_out() {
        let start = Instant::now();
        assert_eq!(
            run_isolated(Job::hangs(1), LIMIT, log()).await,
            Outcome::TimedOut
        );
        assert_eq!(start.elapsed(), LIMIT);
    }

    #[tokio::test(start_paused = true)]
    async fn a_timed_out_job_stops_for_real() {
        let log = log();
        // Job cần 2 giây, giới hạn 500 ms.
        assert_eq!(
            run_isolated(Job::works(1, 2_000), LIMIT, log.clone()).await,
            Outcome::TimedOut
        );
        // Chờ thêm 5 giây: nếu task chưa bị dừng, nó sẽ chạy xong và ghi vào log.
        sleep(Duration::from_secs(5)).await;
        assert!(
            log.lock().unwrap().is_empty(),
            "job đã bị báo hết giờ nhưng vẫn chạy tiếp và ghi vào log"
        );
    }
}
