//! Code của job giả, và `panic_message`. ĐÃ VIẾT SẴN, chỉ đọc, không sửa.

use std::any::Any;
use std::sync::Arc;
use std::time::Duration;

use crate::queue::{Queue, Row};

/// Job làm gì khi chạy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Behavior {
    /// Chạy `ms` mili giây rồi xong (tới cuối: có "tác dụng thật").
    Works(u64),
    /// Chờ mãi một dịch vụ không trả lời.
    Hangs,
    /// Panic với nội dung `hết hàng` sau `ms` mili giây.
    Panics(u64),
}

/// Đếm số job đang chạy (`Queue::running`). Giảm khi job xong, panic, **hoặc bị abort**.
struct RunningGuard(Arc<Queue>);

impl RunningGuard {
    fn enter(queue: Arc<Queue>) -> Self {
        queue.enter_run();
        Self(queue)
    }
}

impl Drop for RunningGuard {
    fn drop(&mut self) {
        self.0.leave_run();
    }
}

/// Chạy code của một job. Chạy tới cuối thì ghi một "tác dụng thật" vào `queue`.
pub async fn run_job(queue: Arc<Queue>, worker: String, row: Row) {
    let _running = RunningGuard::enter(queue.clone());
    match row.behavior {
        Behavior::Works(ms) => tokio::time::sleep(Duration::from_millis(ms)).await,
        Behavior::Hangs => std::future::pending::<()>().await,
        Behavior::Panics(ms) => {
            tokio::time::sleep(Duration::from_millis(ms)).await;
            panic!("hết hàng");
        }
    }
    queue.record_effect(row.id, &worker);
}

/// Nội dung panic, để ghi vào `last_error`. (Bạn đã viết hàm này ở Ngày 14.)
pub fn panic_message(payload: Box<dyn Any + Send>) -> String {
    if let Some(s) = payload.downcast_ref::<&str>() {
        (*s).to_string()
    } else if let Some(s) = payload.downcast_ref::<String>() {
        s.clone()
    } else {
        "unknown panic payload".to_string()
    }
}
