//! Bài 3. Lấy nội dung panic để ghi log.
//!
//! Job panic thì framework không chỉ ghi "job panicked", mà ghi cả lý do, ví dụ
//! `job panicked: called Option::unwrap() on a None value`. Lý do nằm trong `JoinError`:
//! `e.into_panic()` trả `Box<dyn Any + Send>`, một hộp chứa "giá trị bất kỳ".
//!
//! `panic!("chữ cố định")` đặt vào hộp một `&'static str`; `panic!("có {} biến", x)` đặt vào
//! một `String`. Phải thử cả hai kiểu bằng `downcast_ref::<Kiểu>()`: trả `Some(&giá_trị)` nếu
//! trong hộp đúng là kiểu đó, `None` nếu không.
//!
//! Chạy: cargo test panic_message

use std::any::Any;

/// MỤC ĐÍCH: đổi nội dung panic thành chuỗi.
///
/// VIỆC CẦN LÀM:
///   1. `if let Some(s) = payload.downcast_ref::<&str>()` → `(*s).to_string()`
///   2. `else if let Some(s) = payload.downcast_ref::<String>()` → `s.clone()`
///   3. Còn lại (ví dụ `std::panic::panic_any(42)`) → `"unknown panic payload".to_string()`
///
/// TEST: `reads_both_kinds_of_panic_text`, `other_payloads_are_reported_as_unknown`
pub fn panic_message(payload: Box<dyn Any + Send>) -> String {
    if let Some(s) = payload.downcast_ref::<&str>() {
        (*s).to_string()
    } else if let Some(s) = payload.downcast_ref::<String>() {
        s.clone()
    } else {
        "unknown panic payload".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Chạy `f` trong một task, trả nội dung panic của nó.
    async fn panic_of(f: impl FnOnce() + Send + 'static) -> String {
        let err = tokio::spawn(async move { f() }).await.unwrap_err();
        assert!(err.is_panic());
        panic_message(err.into_panic())
    }

    #[tokio::test]
    async fn reads_both_kinds_of_panic_text() {
        assert_eq!(panic_of(|| panic!("hết hàng")).await, "hết hàng");
        let id = 42;
        assert_eq!(panic_of(move || panic!("job {id} lỗi")).await, "job 42 lỗi");
        // `black_box`: để clippy không báo trước rằng unwrap() chắc chắn panic.
        let none: Option<u8> = std::hint::black_box(None);
        assert_eq!(
            panic_of(move || {
                none.unwrap();
            })
            .await,
            "called `Option::unwrap()` on a `None` value"
        );
    }

    #[tokio::test]
    async fn other_payloads_are_reported_as_unknown() {
        assert_eq!(
            panic_of(|| std::panic::panic_any(42u32)).await,
            "unknown panic payload"
        );
    }
}
