//! Job giả lập. ĐÃ VIẾT SẴN, chỉ đọc.

use std::sync::{Arc, Mutex};
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Chạy `ms` mili giây rồi xong.
    Works { ms: u64 },
    /// Không bao giờ xong (ví dụ: chờ một dịch vụ bị treo).
    Hangs,
    /// Panic sau `ms` mili giây (ví dụ: một `unwrap()` sai trong code của job).
    Panics { ms: u64 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Job {
    pub id: u64,
    pub kind: Kind,
}

impl Job {
    pub fn works(id: u64, ms: u64) -> Self {
        Self { id, kind: Kind::Works { ms } }
    }
    pub fn hangs(id: u64) -> Self {
        Self { id, kind: Kind::Hangs }
    }
    pub fn panics(id: u64, ms: u64) -> Self {
        Self { id, kind: Kind::Panics { ms } }
    }
}

/// "Tác dụng" của job: id của mọi job đã chạy **tới cuối**, theo thứ tự xong.
/// Giống một job thật ghi vào database hoặc gửi email: test nhìn vào đây để biết
/// job có thật sự chạy xong, hay có thật sự bị dừng.
pub type Log = Arc<Mutex<Vec<u64>>>;

/// Chạy job. Xong thì ghi id vào `log`.
pub async fn run_job(job: Job, log: Log) {
    match job.kind {
        Kind::Works { ms } => tokio::time::sleep(Duration::from_millis(ms)).await,
        Kind::Hangs => std::future::pending::<()>().await,
        Kind::Panics { ms } => {
            tokio::time::sleep(Duration::from_millis(ms)).await;
            panic!("job {} failed", job.id);
        }
    }
    log.lock().unwrap().push(job.id);
}
