//! Bài 2. Chạy nhiều job cùng lúc, có giới hạn, và dừng nhận job mới khi tắt.
//!
//! Chạy từng job một (Ngày 12) thì chậm. Chạy **tất cả** cùng lúc thì 10.000 job mở 10.000
//! kết nối database: database từ chối, mọi thứ hỏng. Cách ở giữa: tối đa `concurrency` job
//! cùng lúc. Framework: biến `JOBS_CONCURRENCY` (mặc định 4), `crates/jobs/src/worker.rs`.
//!
//! Hai công cụ mới:
//!
//! | Công cụ                    | Làm gì                                                        |
//! |----------------------------|---------------------------------------------------------------|
//! | `Semaphore::new(n)`        | Có `n` "vé". `acquire_owned().await` lấy một vé (hết vé thì **chờ**). Vé bị hủy (drop) thì trả lại |
//! | `CancellationToken`        | Cờ "đang tắt" của tokio-util. `cancel()` bật cờ; `cancelled().await` chờ cờ bật; `is_cancelled()` hỏi ngay. Giống `watch<bool>` + `stopped()` của Ngày 12, gọn hơn |
//!
//! Framework dùng đúng `CancellationToken` cho cả server HTTP và worker
//! (`crates/kernel/src/shutdown.rs`: Ctrl-C lần đầu gọi `token.cancel()`).
//!
//! THỨ TỰ LÀM:
//!   1. `run_pool`, bước 1–5 (bỏ qua `token`): cargo test -- limits hung panic
//!   2. thêm bước 6 (tắt): cargo test -- cancel
//!
//!   Cuối cùng: cargo test pool

use std::sync::Arc;
use std::time::Duration;

use tokio::sync::Semaphore;
use tokio::task::JoinSet;
use tokio_util::sync::CancellationToken;

use crate::isolate::{Outcome, run_isolated};
use crate::job::{Job, Log};

/// Kết quả khi pool dừng. Mọi danh sách là id, **xếp tăng dần**.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Report {
    pub done: Vec<u64>,
    pub timed_out: Vec<u64>,
    pub panicked: Vec<u64>,
    /// Job chưa được bắt đầu vì có lệnh tắt (trả lại hàng đợi).
    pub not_started: Vec<u64>,
}

/// MỤC ĐÍCH: chạy `jobs`, tối đa `concurrency` job cùng lúc, mỗi job giới hạn `limit`.
/// Khi `token` bị hủy: không bắt đầu job mới; chờ các job đang chạy xong (mỗi job đã có
/// giới hạn `limit` của riêng nó, nên không chờ mãi).
///
/// VIỆC CẦN LÀM:
///   1. `concurrency == 0` thì coi như 1.
///      `let slots = Arc::new(Semaphore::new(concurrency));`
///      `let mut tasks = JoinSet::new();`
///      `let mut report = Report::default();`
///   2. Đi qua job: `let mut queue = jobs.into_iter();` rồi `while let Some(job) = queue.next() { ... }`
///      (dùng `queue` có tên, vì bước 6 cần lấy các job còn lại).
///   3. Trong vòng lặp, **lấy vé trước khi tạo task**:
///      `let permit = slots.clone().acquire_owned().await.expect("semaphore is never closed");`
///      Hết vé thì vòng lặp dừng ở đây cho tới khi có job xong: tối đa `concurrency` task.
///   4. Tạo task, giữ vé tới khi job xong:
///      ```text
///      let log = log.clone();
///      tasks.spawn(async move {
///          let outcome = run_isolated(job, limit, log).await;
///          drop(permit);              // trả vé: job khác được bắt đầu
///          (job.id, outcome)
///      });
///      ```
///   5. Sau vòng lặp, chờ hết các task và ghi kết quả:
///      ```text
///      while let Some(result) = tasks.join_next().await {
///          let (id, outcome) = result.expect("run_isolated does not panic");
///          match outcome { Outcome::Done => report.done.push(id), ... }
///      }
///      ```
///      Rồi `.sort()` cả bốn danh sách (task xong theo thứ tự bất kỳ). Trả `report`.
///   6. Tắt: thay bước 3 bằng một `select!` ưu tiên tắt (giống Ngày 12):
///      ```text
///      let permit = tokio::select! {
///          biased;
///          _ = token.cancelled() => {
///              report.not_started.push(job.id);
///              report.not_started.extend(queue.map(|j| j.id));   // các job còn lại
///              break;
///          }
///          permit = slots.clone().acquire_owned() => permit.expect("semaphore is never closed"),
///      };
///      ```
///      `queue.map(...)` lấy luôn `queue` (move), nên sau đó phải `break` ngay; compiler sẽ
///      nhắc nếu bạn quên. `break` thoát vòng lặp, bước 5 vẫn chạy để chờ các job đang chạy.
///
/// VÌ SAO LẤY VÉ TRƯỚC `spawn`: nếu `spawn` trước rồi mới lấy vé trong task, vòng lặp tạo
///   ngay 10.000 task đang chờ vé. Số job *chạy* vẫn đúng `concurrency`, nhưng 10.000 task
///   chiếm bộ nhớ, và khi tắt phải dọn hết chúng. Lấy vé trước thì hàng đợi chính là `queue`.
///
/// TEST: `concurrency_limits_jobs_running_at_once`, `zero_concurrency_means_one`,
///       `a_hung_job_does_not_block_the_others`, `a_panic_does_not_stop_the_pool`,
///       `cancel_stops_starting_new_jobs`, `cancel_before_start_runs_nothing`
pub async fn run_pool(
    jobs: Vec<Job>,
    concurrency: usize,
    limit: Duration,
    log: Log,
    token: CancellationToken,
) -> Report {
    let slots = Arc::new(Semaphore::new(concurrency.max(1)));
    let mut tasks = JoinSet::new();
    let mut report = Report::default();

    let mut queue = jobs.into_iter();

    while let Some(job) = queue.next() {
        let permit = tokio::select! {
            biased;
            _ = token.cancelled() => {
                report.not_started.push(job.id);
                report.not_started.extend(queue.map(|j| j.id));
                break;
            }
            permit = slots.clone().acquire_owned() => permit.expect("semaphore is never closed"),
        };
        let log = log.clone();

        tasks.spawn(async move {
            let outcome = run_isolated(job, limit, log).await;
            drop(permit);
            (job.id, outcome)
        });
    }

    while let Some(result) = tasks.join_next().await {
        let (id, outcome) = result.expect("run_isolated does not panic");
        match outcome {
            Outcome::Done => report.done.push(id),
            Outcome::TimedOut => report.timed_out.push(id),
            Outcome::Panicked => report.panicked.push(id),
        }
    }

    report.done.sort();
    report.timed_out.sort();
    report.panicked.sort();
    report.not_started.sort();

    report
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::time::{Instant, sleep};

    const LIMIT: Duration = Duration::from_millis(500);

    fn ids(v: &[u64]) -> Vec<u64> {
        v.to_vec()
    }

    #[tokio::test(start_paused = true)]
    async fn concurrency_limits_jobs_running_at_once() {
        let jobs = (1..=4).map(|id| Job::works(id, 100)).collect();
        let start = Instant::now();
        let report = run_pool(jobs, 2, LIMIT, Log::default(), CancellationToken::new()).await;
        assert_eq!(report.done, ids(&[1, 2, 3, 4]));
        // 4 job × 100 ms, 2 job cùng lúc: 200 ms. (Không giới hạn: 100 ms. Từng cái: 400 ms.)
        assert_eq!(start.elapsed(), Duration::from_millis(200));
    }

    #[tokio::test(start_paused = true)]
    async fn zero_concurrency_means_one() {
        let jobs = (1..=3).map(|id| Job::works(id, 100)).collect();
        let start = Instant::now();
        let report = run_pool(jobs, 0, LIMIT, Log::default(), CancellationToken::new()).await;
        assert_eq!(report.done, ids(&[1, 2, 3]));
        assert_eq!(start.elapsed(), Duration::from_millis(300));
    }

    #[tokio::test(start_paused = true)]
    async fn a_hung_job_does_not_block_the_others() {
        let jobs = vec![Job::hangs(1), Job::works(2, 100), Job::works(3, 100)];
        let start = Instant::now();
        let report = run_pool(jobs, 2, LIMIT, Log::default(), CancellationToken::new()).await;
        assert_eq!(report.timed_out, ids(&[1]));
        assert_eq!(report.done, ids(&[2, 3]));
        // Job 1 giữ một chỗ tới 500 ms; chỗ còn lại chạy job 2 (0–100) và job 3 (100–200).
        assert_eq!(start.elapsed(), LIMIT);
    }

    #[tokio::test(start_paused = true)]
    async fn a_panic_does_not_stop_the_pool() {
        let jobs = vec![Job::works(1, 50), Job::panics(2, 10), Job::works(3, 50)];
        let log = Log::default();
        let report = run_pool(jobs, 1, LIMIT, log.clone(), CancellationToken::new()).await;
        assert_eq!(report.panicked, ids(&[2]));
        assert_eq!(report.done, ids(&[1, 3]));
        assert_eq!(*log.lock().unwrap(), vec![1, 3]);
    }

    #[tokio::test(start_paused = true)]
    async fn cancel_stops_starting_new_jobs() {
        let jobs = (1..=6).map(|id| Job::works(id, 100)).collect();
        let token = CancellationToken::new();
        let cancel = token.clone();
        tokio::spawn(async move {
            sleep(Duration::from_millis(150)).await;
            cancel.cancel();
        });
        let start = Instant::now();
        let report = run_pool(jobs, 2, LIMIT, Log::default(), token).await;
        // 0 ms: bắt đầu 1, 2. 100 ms: 1, 2 xong; bắt đầu 3, 4. 150 ms: tắt.
        // 3, 4 đang chạy được làm xong ở 200 ms. 5, 6 không bắt đầu.
        assert_eq!(report.done, ids(&[1, 2, 3, 4]));
        assert_eq!(report.not_started, ids(&[5, 6]));
        assert_eq!(start.elapsed(), Duration::from_millis(200));
    }

    #[tokio::test(start_paused = true)]
    async fn cancel_before_start_runs_nothing() {
        let jobs = (1..=3).map(|id| Job::works(id, 100)).collect();
        let token = CancellationToken::new();
        token.cancel();
        let log = Log::default();
        let report = run_pool(jobs, 2, LIMIT, log.clone(), token).await;
        assert_eq!(report.not_started, ids(&[1, 2, 3]));
        assert!(report.done.is_empty());
        assert!(log.lock().unwrap().is_empty());
    }
}
