//! Mảnh 1. `AbortOnDrop`. Đề: `DE_BAI.md`, mục "Mảnh 1".
//!
//! Viết **từ trí nhớ** (không mở `day14/reading/src/abort_on_drop.rs`): bạn đã viết nó rồi.
//! Struct đã khai báo; việc của bạn là cài trait cho nó, để mọi test dưới đây qua.

use tokio::task::AbortHandle;

/// Giữ `AbortHandle` của một task; bị hủy (drop) thì dừng task đó.
pub struct AbortOnDrop(pub AbortHandle);

// Viết `impl ... for AbortOnDrop { ... }` ở đây.

impl Drop for AbortOnDrop {
    fn drop(&mut self) {
        self.0.abort();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Duration;
    use tokio::time::sleep;

    fn task(flag: &Arc<AtomicBool>) -> tokio::task::JoinHandle<()> {
        let flag = flag.clone();
        tokio::spawn(async move {
            sleep(Duration::from_millis(100)).await;
            flag.store(true, Ordering::SeqCst);
        })
    }

    #[tokio::test(start_paused = true)]
    async fn dropping_the_guard_stops_the_task() {
        let flag = Arc::new(AtomicBool::new(false));
        let handle = task(&flag);
        let guard = AbortOnDrop(handle.abort_handle());
        drop(guard);
        sleep(Duration::from_secs(1)).await;
        assert!(!flag.load(Ordering::SeqCst), "task vẫn chạy sau khi guard bị hủy");
        assert!(handle.await.unwrap_err().is_cancelled());
    }

    #[tokio::test(start_paused = true)]
    async fn a_live_guard_lets_the_task_finish() {
        let flag = Arc::new(AtomicBool::new(false));
        let handle = task(&flag);
        let _guard = AbortOnDrop(handle.abort_handle());
        handle.await.unwrap();
        assert!(flag.load(Ordering::SeqCst));
    }
}
