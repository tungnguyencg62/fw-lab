//! Bài 3. Worker chạy job và tắt êm (graceful shutdown).
//!
//! Khi deploy bản mới (`docker compose up -d`, `template/docs/deploy.md` mục 4), container cũ
//! nhận tín hiệu tắt. Worker phải:
//!   1. **Ngừng nhận** job mới ngay.
//!   2. Cho job **đang chạy** thêm một khoảng `grace` để làm xong.
//!   3. Quá `grace` mà chưa xong: bỏ dở job đó và **trả lại hàng đợi** (để worker mới chạy lại).
//!   4. Job **chưa bắt đầu** cũng trả lại hàng đợi. Không job nào bị mất.
//!
//! Framework: `crates/jobs/src/worker.rs` làm đúng 4 điều này, với hàng đợi là bảng Postgres
//! (`docs/Phase_5.md` mục "Khi tắt"; `SHUTDOWN_TIMEOUT_SECS`). Ở đây hàng đợi là một channel.
//!
//! Thử bằng tay sau khi xong: `cargo run --example worker`, đợi vài job chạy, nhấn Ctrl-C.
//!
//! THỨ TỰ LÀM:
//!   1. `run_worker`, bước 1–3 (chưa xử lý tắt giữa job): cargo test -- closes idle
//!   2. bước 4 (tắt giữa job): cargo test -- grace never_lost
//!
//!   Cuối cùng: cargo test worker

use std::time::Duration;

use tokio::sync::{mpsc, watch};
use tokio::time::sleep;

use crate::select::stopped;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Job {
    pub id: u64,
    /// Thời gian job cần để chạy xong (giả lập bằng `sleep`).
    pub duration_ms: u64,
}

/// Kết quả khi worker dừng.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Report {
    /// id các job đã chạy xong, theo thứ tự.
    pub done: Vec<u64>,
    /// id các job trả lại hàng đợi (bị bỏ dở hoặc chưa bắt đầu), theo thứ tự.
    pub requeued: Vec<u64>,
}

/// Chạy một job. ĐÃ VIẾT SẴN.
async fn run_job(job: &Job) {
    sleep(Duration::from_millis(job.duration_ms)).await;
}

/// Đang tắt và đã hết thời gian ân hạn. ĐÃ VIẾT SẴN.
/// Chờ cờ tắt (trả về ngay nếu đã bật từ trước), rồi chờ thêm `grace`.
async fn grace_expired(stop: &mut watch::Receiver<bool>, grace: Duration) {
    stopped(stop).await;
    sleep(grace).await;
}

/// MỤC ĐÍCH: lấy job từ `jobs` và chạy lần lượt cho tới khi channel đóng hoặc có lệnh tắt.
///
/// VIỆC CẦN LÀM:
///   1. `let mut report = Report::default();`
///   2. Vòng lặp `loop { ... }`. Đầu mỗi vòng, lấy job kế tiếp, **ưu tiên tắt**
///      (giống `recv_until_stopped` của Bài 2):
///      ```text
///      let job = tokio::select! {
///          biased;
///          _ = stopped(&mut stop) => break,
///          job = jobs.recv() => match job {
///              Some(job) => job,
///              None => break,          // channel đóng, hết việc
///          },
///      };
///      ```
///   3. Chạy job. Bản đơn giản (làm trước, cho qua 2 test đầu):
///      `run_job(&job).await; report.done.push(job.id);`
///   4. Bản đầy đủ: thay bước 3 bằng một `select!` thứ hai, giữa "job xong" và "hết ân hạn":
///      ```text
///      tokio::select! {
///          _ = run_job(&job) => report.done.push(job.id),
///          _ = grace_expired(&mut stop, grace) => {
///              report.requeued.push(job.id);   // bỏ dở: run_job bị hủy
///              break;
///          }
///      }
///      ```
///      Không có `biased;` ở đây: job xong trước thì `done`, hết ân hạn trước thì trả lại.
///      Tắt khi job đang chạy nhưng job xong **trong** ân hạn: nhánh đầu thắng, job vào
///      `done`; vòng lặp quay lại bước 2, `stopped` đã bật nên `break`.
///   5. Sau vòng lặp, các job còn trong channel là job **chưa bắt đầu**: trả lại hết.
///      `while let Ok(job) = jobs.try_recv() { report.requeued.push(job.id); }`
///      (`try_recv`: lấy ngay nếu có, không chờ.)
///   6. Trả `report`.
///
/// VỀ `run_job` BỊ HỦY: an toàn ở đây vì `run_job` chỉ `sleep`. Job thật (gửi email, ghi
///   database) bị hủy giữa chừng có thể đã làm được một nửa. Vì vậy job của framework phải
///   **idempotent**: chạy lại lần hai không gây hại (Ngày 46).
///
/// TEST: `processes_jobs_until_the_channel_closes`, `stops_at_once_when_idle`,
///       `a_running_job_finishes_within_the_grace_period`,
///       `a_job_past_the_grace_period_is_requeued`, `jobs_not_started_are_never_lost`
pub async fn run_worker(
    mut jobs: mpsc::Receiver<Job>,
    mut stop: watch::Receiver<bool>,
    grace: Duration,
) -> Report {
    let mut report = Report::default();

    loop {
        let job = tokio::select! {
            biased;
            _ = stopped(&mut stop) => break,
            job = jobs.recv() => match job {
                Some(job) => job,
                None => break
            }
        };
        // run_job(&job).await;
        // report.done.push(job.id);
        tokio::select! {
            _ = run_job(&job) => report.done.push(job.id),
            _ = grace_expired(&mut stop, grace) =>{
                report.requeued.push(job.id);
                break;
            }
        }
    }

    while let Ok(job) = jobs.try_recv() {
        report.requeued.push(job.id);
    }

    report
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::time::Instant;

    const GRACE: Duration = Duration::from_millis(200);

    fn job(id: u64, duration_ms: u64) -> Job {
        Job { id, duration_ms }
    }

    /// Đưa các job vào hàng đợi. Trả Sender để test tự quyết định lúc đóng channel.
    async fn queue(jobs: Vec<Job>) -> (mpsc::Sender<Job>, mpsc::Receiver<Job>) {
        let (tx, rx) = mpsc::channel(16);
        for j in jobs {
            tx.send(j).await.unwrap();
        }
        (tx, rx)
    }

    /// Bật cờ tắt sau `after_ms`.
    fn stop_after(after_ms: u64) -> watch::Receiver<bool> {
        let (stop_tx, stop) = watch::channel(false);
        tokio::spawn(async move {
            sleep(Duration::from_millis(after_ms)).await;
            let _ = stop_tx.send(true);
            // Giữ stop_tx sống thêm, để `stopped` thấy cờ đã bật chứ không thấy bên gửi bị hủy.
            sleep(Duration::from_secs(3600)).await;
        });
        stop
    }

    #[tokio::test(start_paused = true)]
    async fn processes_jobs_until_the_channel_closes() {
        let (tx, rx) = queue(vec![job(1, 100), job(2, 100), job(3, 100)]).await;
        drop(tx);
        let (_stop_tx, stop) = watch::channel(false);
        let start = Instant::now();
        let report = run_worker(rx, stop, GRACE).await;
        assert_eq!(report.done, vec![1, 2, 3]);
        assert!(report.requeued.is_empty());
        assert_eq!(start.elapsed(), Duration::from_millis(300));
    }

    #[tokio::test(start_paused = true)]
    async fn stops_at_once_when_idle() {
        let (_tx, rx) = queue(vec![]).await;
        let start = Instant::now();
        let report = run_worker(rx, stop_after(0), GRACE).await;
        assert_eq!(report, Report::default());
        assert_eq!(start.elapsed(), Duration::ZERO);
    }

    #[tokio::test(start_paused = true)]
    async fn a_running_job_finishes_within_the_grace_period() {
        let (_tx, rx) = queue(vec![job(1, 100), job(2, 100)]).await;
        let start = Instant::now();
        // Tắt ở 50 ms: job 1 đang chạy, xong ở 100 ms (trong ân hạn 200 ms). Job 2 chưa bắt đầu.
        let report = run_worker(rx, stop_after(50), GRACE).await;
        assert_eq!(report.done, vec![1]);
        assert_eq!(report.requeued, vec![2]);
        assert_eq!(start.elapsed(), Duration::from_millis(100));
    }

    #[tokio::test(start_paused = true)]
    async fn a_job_past_the_grace_period_is_requeued() {
        let (_tx, rx) = queue(vec![job(1, 1_000), job(2, 100)]).await;
        let start = Instant::now();
        // Tắt ở 50 ms; ân hạn tới 250 ms; job 1 cần tới 1000 ms: bị bỏ dở và trả lại.
        let report = run_worker(rx, stop_after(50), GRACE).await;
        assert!(report.done.is_empty());
        assert_eq!(report.requeued, vec![1, 2]);
        assert_eq!(start.elapsed(), Duration::from_millis(250));
    }

    #[tokio::test(start_paused = true)]
    async fn jobs_not_started_are_never_lost() {
        let jobs = (1..=5).map(|id| job(id, 100)).collect();
        let (_tx, rx) = queue(jobs).await;
        let start = Instant::now();
        // Job 1: 0–100. Job 2: 100–200. Tắt ở 150 (job 2 đang chạy, xong trong ân hạn).
        let report = run_worker(rx, stop_after(150), GRACE).await;
        assert_eq!(report.done, vec![1, 2]);
        assert_eq!(report.requeued, vec![3, 4, 5]);
        assert_eq!(start.elapsed(), Duration::from_millis(200));
    }
}
