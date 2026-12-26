//! Mảnh 2. `supervise`: task trông một job. Đề: `DE_BAI.md`, mục "Mảnh 2".
//!
//! Test của mảnh này nằm ở `worker.rs` (supervise chỉ chạy được khi có worker gọi nó).

use std::sync::Arc;
use std::time::Duration;

use tokio::sync::{Notify, OwnedSemaphorePermit};

use crate::{
    guard::AbortOnDrop,
    job::{panic_message, run_job},
    queue::{Queue, Row},
};

/// Chạy một job và ghi kết quả. Hành vi: xem `DE_BAI.md`, "Mảnh 2".
///
/// `job.attempts` là số lần chạy của lần này (`claim` đã tăng).
pub async fn supervise(
    queue: Arc<Queue>,
    worker: String,
    job: Row,
    job_timeout: Duration,
    permit: OwnedSemaphorePermit,
    finished: Arc<Notify>,
) {
    let run = tokio::spawn(run_job(queue.clone(), worker.clone(), job.clone()));

    let _guard = AbortOnDrop(run.abort_handle());

    let result = match tokio::time::timeout(job_timeout, run).await {
        Ok(Ok(())) => Ok(()),
        Ok(Err(e)) if e.is_panic() => {
            Err(format!("job panicked: {}", panic_message(e.into_panic())))
        }

        Ok(Err(_)) => Err("job task was cancelled".to_string()),
        Err(_) => Err(format!("timed out after {:?}", job_timeout)),
    };

    match result {
        Ok(()) => {
            queue.mark_done(job.id, &worker, job.attempts);
        }
        Err(err_msg) => {
            queue.mark_failed(job.id, &worker, job.attempts, &err_msg);
        }
    }

    drop(permit);
    finished.notify_one();
}
