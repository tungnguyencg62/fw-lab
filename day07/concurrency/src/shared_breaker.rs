//! Bài 3. Một cầu dao dùng chung cho mọi thread.
//!
//! Mọi request (mỗi request một thread) phải hỏi **cùng một** cầu dao, nên bọc nó trong
//! `Arc<Mutex<Breaker>>`.
//!
//! BÀI HỌC CHÍNH: **không giữ khóa trong lúc gọi ra ngoài**. Gọi Redis có thể mất 500 ms.
//! Nếu giữ khóa của cầu dao suốt 500 ms đó, mọi request khác phải chờ khóa: cả server
//! chạy **từng request một**. Đây cũng là lỗi số 2 của code cũ (`design.md` mục 14):
//! giữ transaction của database trong lúc gọi HTTP sang Centrifugo.
//!
//! Cách đúng: khóa → hỏi → **mở khóa** → gọi ra ngoài → khóa → ghi kết quả → mở khóa.
//!
//! THỨ TỰ LÀM:
//!   1. `call`      → cargo test shared_breaker
//!
//! (Bài này chỉ một hàm, nhưng là hàm quan trọng nhất của ngày.)

use std::sync::{Arc, Mutex};

use crate::breaker::Breaker;

pub type SharedBreaker = Arc<Mutex<Breaker>>;

/// Lỗi khi gọi qua cầu dao.
#[derive(Debug, PartialEq)]
pub enum CallError<E> {
    /// Cầu dao từ chối: thao tác **không được chạy**.
    Rejected,
    /// Thao tác đã chạy và trả lỗi `E`.
    Failed(E),
}

/// MỤC ĐÍCH: chạy `op` nếu cầu dao cho phép, rồi báo kết quả cho cầu dao.
///
/// VIỆC CẦN LÀM:
///   1. Hỏi cầu dao, trong một khối riêng để khóa được mở ngay khi ra khỏi khối:
///      ```text
///      let allowed = {
///          let mut b = breaker.lock().unwrap();
///          b.allow(now_ms)
///      }; // `b` bị hủy ở đây → khóa được mở
///      ```
///      Hoặc viết gọn một dòng: `let allowed = breaker.lock().unwrap().allow(now_ms);`
///      (khóa tạm chỉ sống tới hết câu lệnh đó).
///   2. Nếu không được phép: trả `Err(CallError::Rejected)`. **Không** gọi `op`.
///   3. Gọi `op()`. Lúc này **không** được giữ khóa.
///   4. Theo kết quả của `op`:
///      - `Ok(v)`: khóa, gọi `on_success()`, trả `Ok(v)`.
///      - `Err(e)`: khóa, gọi `on_failure(now_ms)`, trả `Err(CallError::Failed(e))`.
///
/// VỀ `FnOnce`: `op` chỉ được gọi tối đa một lần (Ngày 6, bảng Fn/FnMut/FnOnce).
///
/// VÍ DỤ:
///   - Cầu dao đang Closed, `op` trả `Ok(5)` → `Ok(5)`.
///   - Cầu dao đang Open → `Err(Rejected)`, `op` không chạy.
///
/// TEST: mọi test trong file này. Test `op_runs_without_the_lock_held` kiểm tra bước 3:
///   bên trong `op`, test thử lấy khóa; nếu bạn còn giữ khóa thì test thất bại.
pub fn call<T, E>(
    breaker: &SharedBreaker,
    now_ms: u64,
    op: impl FnOnce() -> Result<T, E>,
) -> Result<T, CallError<E>> {
    let allowed = breaker.lock().unwrap().allow(now_ms);
    if !allowed {
        return Err(CallError::Rejected);
    }

    match op() {
        Ok(v) => {
            breaker.lock().unwrap().on_success();
            Ok(v)
        }
        Err(e) => {
            breaker.lock().unwrap().on_failure(now_ms);

            Err(CallError::Failed(e))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::breaker::State;
    use std::thread;

    fn shared(threshold: u32) -> SharedBreaker {
        Arc::new(Mutex::new(Breaker::new(threshold, 1_000)))
    }

    #[test]
    fn a_success_passes_the_value_through() {
        let b = shared(3);
        assert_eq!(call(&b, 0, || Ok::<_, String>(5)), Ok(5));
        assert_eq!(b.lock().unwrap().state(), State::Closed { failures: 0 });
    }

    #[test]
    fn a_failure_is_counted() {
        let b = shared(3);
        assert_eq!(
            call(&b, 0, || Err::<(), _>("redis chết")),
            Err(CallError::Failed("redis chết"))
        );
        assert_eq!(b.lock().unwrap().state(), State::Closed { failures: 1 });
    }

    #[test]
    fn rejected_calls_do_not_run_the_operation() {
        let b = shared(1);
        let _ = call(&b, 0, || Err::<(), _>("lỗi"));
        let mut ran = false;
        let result = call(&b, 10, || {
            ran = true;
            Ok::<_, &str>(())
        });
        assert_eq!(result, Err(CallError::Rejected));
        assert!(!ran, "cầu dao đang ngắt: thao tác không được chạy");
    }

    #[test]
    fn op_runs_without_the_lock_held() {
        let b = shared(3);
        let result = call(&b, 0, || {
            // Nếu `call` còn giữ khóa ở đây, `try_lock` thất bại.
            let free = b.try_lock().is_ok();
            Ok::<_, ()>(free)
        });
        assert_eq!(result, Ok(true), "đang giữ khóa trong lúc chạy op");
    }

    #[test]
    fn many_threads_open_the_breaker() {
        let b = shared(3);
        let outcomes: Vec<Result<(), CallError<&str>>> = thread::scope(|s| {
            let handles: Vec<_> = (0..8)
                .map(|_| s.spawn(|| call(&b, 500, || Err("redis chết"))))
                .collect();
            handles.into_iter().map(|h| h.join().unwrap()).collect()
        });
        let failed = outcomes
            .iter()
            .filter(|r| matches!(r, Err(CallError::Failed(_))))
            .count();
        let rejected = outcomes
            .iter()
            .filter(|r| matches!(r, Err(CallError::Rejected)))
            .count();
        assert_eq!(failed + rejected, 8);
        assert!(
            failed >= 3,
            "cần ít nhất 3 lần lỗi thật để ngắt, có {failed}"
        );
        assert_eq!(b.lock().unwrap().state(), State::Open { until_ms: 1_500 });
    }
}
