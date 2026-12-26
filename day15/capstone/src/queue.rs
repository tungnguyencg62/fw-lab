//! "Database" của bài: bảng job trong bộ nhớ. ĐÃ VIẾT SẴN, chỉ đọc, không sửa.
//!
//! Mỗi hàm ứng với một câu SQL của framework (`crates/jobs/src/store.rs`). Thời gian dùng
//! `tokio::time::Instant`, nên test với `start_paused = true` điều khiển được đồng hồ.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::time::Instant;

use crate::job::Behavior;

/// Job lỗi (còn lượt thử) được thử lại sau khoảng này.
pub const RETRY_DELAY: Duration = Duration::from_secs(1);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Status {
    /// Chờ được lấy; chưa tới `run_at` thì chưa ai được lấy.
    Pending { run_at: Instant },
    /// Một worker đang giữ job tới `lease_until`. Quá hạn mà chưa xong thì bị `reap`.
    Running { worker: String, lease_until: Instant },
    Done,
    Dead,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub id: u64,
    pub behavior: Behavior,
    pub status: Status,
    /// Số lần đã được lấy (`claim` tăng 1; `release` giảm 1).
    pub attempts: u32,
    pub max_attempts: u32,
    /// Lỗi của lần thất bại gần nhất.
    pub last_error: Option<String>,
}

/// Kết quả của `mark_failed`.
#[derive(Debug, PartialEq, Eq)]
pub enum Failed {
    /// Còn lượt thử: job về hàng đợi, chạy lại sau `RETRY_DELAY`.
    Retrying,
    /// Hết lượt thử.
    Dead,
    /// Job không còn thuộc worker này ở lần chạy này (đã bị `reap` và worker khác lấy): bỏ qua.
    Stale,
}

#[derive(Debug)]
pub struct Queue {
    rows: Mutex<BTreeMap<u64, Row>>,
    effects: Mutex<Vec<(u64, String)>>,
    running: AtomicUsize,
    max_running: AtomicUsize,
}

impl Queue {
    pub fn new(jobs: Vec<(u64, Behavior)>, max_attempts: u32) -> Arc<Self> {
        let now = Instant::now();
        let rows = jobs
            .into_iter()
            .map(|(id, behavior)| {
                let row = Row {
                    id,
                    behavior,
                    status: Status::Pending { run_at: now },
                    attempts: 0,
                    max_attempts,
                    last_error: None,
                };
                (id, row)
            })
            .collect();
        Arc::new(Self {
            rows: Mutex::new(rows),
            effects: Mutex::default(),
            running: AtomicUsize::new(0),
            max_running: AtomicUsize::new(0),
        })
    }

    /// Lấy tối đa `free` job đã tới giờ chạy, đánh dấu là của `worker`, tăng `attempts`.
    /// Trả về bản sao các dòng vừa lấy (đã có `attempts` mới).
    pub fn claim(&self, worker: &str, free: usize, lease: Duration) -> Vec<Row> {
        let now = Instant::now();
        let mut rows = self.rows.lock().unwrap();
        let mut claimed = Vec::new();
        for row in rows.values_mut() {
            if claimed.len() >= free {
                break;
            }
            if matches!(row.status, Status::Pending { run_at } if run_at <= now) {
                row.status = Status::Running {
                    worker: worker.to_string(),
                    lease_until: now + lease,
                };
                row.attempts += 1;
                claimed.push(row.clone());
            }
        }
        claimed
    }

    fn owned(row: &Row, worker: &str, attempt: u32) -> bool {
        matches!(&row.status, Status::Running { worker: w, .. } if w == worker)
            && row.attempts == attempt
    }

    /// Ghi "xong". `false` nếu job không còn là của `worker` ở lần chạy `attempt`.
    pub fn mark_done(&self, id: u64, worker: &str, attempt: u32) -> bool {
        let mut rows = self.rows.lock().unwrap();
        match rows.get_mut(&id) {
            Some(row) if Self::owned(row, worker, attempt) => {
                row.status = Status::Done;
                true
            }
            _ => false,
        }
    }

    /// Ghi "lỗi" kèm nội dung lỗi: thử lại sau `RETRY_DELAY`, hoặc chết nếu hết lượt thử.
    pub fn mark_failed(&self, id: u64, worker: &str, attempt: u32, error: &str) -> Failed {
        let mut rows = self.rows.lock().unwrap();
        let Some(row) = rows.get_mut(&id) else {
            return Failed::Stale;
        };
        if !Self::owned(row, worker, attempt) {
            return Failed::Stale;
        }
        row.last_error = Some(error.to_string());
        if row.attempts >= row.max_attempts {
            row.status = Status::Dead;
            Failed::Dead
        } else {
            row.status = Status::Pending {
                run_at: Instant::now() + RETRY_DELAY,
            };
            Failed::Retrying
        }
    }

    /// Job nào hết lease thì trả về hàng đợi. Trả `(id, worker đang giữ)`.
    pub fn reap(&self) -> Vec<(u64, String)> {
        let now = Instant::now();
        let mut rows = self.rows.lock().unwrap();
        let mut reaped = Vec::new();
        for row in rows.values_mut() {
            if let Status::Running { worker, lease_until } = &row.status
                && *lease_until <= now
            {
                reaped.push((row.id, worker.clone()));
                row.status = Status::Pending { run_at: now };
            }
        }
        reaped
    }

    /// Khi worker tắt: trả mọi job nó đang giữ về hàng đợi, **không tính** lần chạy dở
    /// (`attempts` giảm 1). Trả số job đã trả.
    pub fn release(&self, worker: &str) -> usize {
        let now = Instant::now();
        let mut rows = self.rows.lock().unwrap();
        let mut n = 0;
        for row in rows.values_mut() {
            if matches!(&row.status, Status::Running { worker: w, .. } if w == worker) {
                row.status = Status::Pending { run_at: now };
                row.attempts -= 1;
                n += 1;
            }
        }
        n
    }

    // --- Dành cho test và quan sát ---

    /// Không còn job nào chờ hoặc đang chạy.
    pub fn all_finished(&self) -> bool {
        let rows = self.rows.lock().unwrap();
        rows.values()
            .all(|r| matches!(r.status, Status::Done | Status::Dead))
    }

    pub fn row(&self, id: u64) -> Option<Row> {
        self.rows.lock().unwrap().get(&id).cloned()
    }

    /// "Tác dụng thật" (gửi email, trừ tiền...): `(id job, worker)` mỗi khi một job **chạy tới cuối**.
    pub fn effects(&self) -> Vec<(u64, String)> {
        self.effects.lock().unwrap().clone()
    }

    /// Số task job đang chạy ngay lúc này. Về 0 khi mọi job đã xong hoặc bị abort.
    pub fn running(&self) -> usize {
        self.running.load(Ordering::SeqCst)
    }

    /// Số task job chạy cùng lúc nhiều nhất từ đầu tới giờ.
    pub fn max_running(&self) -> usize {
        self.max_running.load(Ordering::SeqCst)
    }

    pub(crate) fn enter_run(&self) {
        let now = self.running.fetch_add(1, Ordering::SeqCst) + 1;
        self.max_running.fetch_max(now, Ordering::SeqCst);
    }

    pub(crate) fn leave_run(&self) {
        self.running.fetch_sub(1, Ordering::SeqCst);
    }

    pub(crate) fn record_effect(&self, id: u64, worker: &str) {
        self.effects.lock().unwrap().push((id, worker.to_string()));
    }
}
