//! Bài 2. Closure: hàm không tên, mang theo được biến xung quanh nó.
//!
//! ```text
//! let rate = 10;
//! let discount = |price: u64| price - price * rate / 100;   // closure "mang" biến rate
//! discount(50_000)  // 45_000
//! ```
//!
//! Một hàm nhận closure phải nói closure đó được gọi thế nào:
//!
//! | Viết                  | Gọi được   | Closure được phép                        | Ví dụ                    |
//! |-----------------------|------------|------------------------------------------|--------------------------|
//! | `impl Fn(u64) -> u64` | nhiều lần  | chỉ **đọc** biến mang theo               | công thức giảm giá       |
//! | `impl FnMut(u32) -> R`| nhiều lần  | **sửa** biến mang theo (ví dụ đếm số lần)| thao tác có thể thử lại  |
//! | `impl FnOnce() -> R`  | **một** lần| **lấy luôn** biến mang theo (move)       | việc chạy một lần khi tắt|
//!
//! Trong framework: middleware của axum là một closure; job được thử lại
//! (`crates/jobs`); FCM được thử lại (Phase 9).
//!
//! THỨ TỰ LÀM:
//!   1. `apply_to_all`      → cargo test retry::tests::apply
//!   2. `percent_off`       → cargo test retry::tests::percent
//!   3. `retry`             → cargo test retry::tests::retry
//!
//!   Cuối cùng: cargo test retry

/// MỤC ĐÍCH: áp dụng một quy tắc tính giá cho mọi giá trong danh sách.
///
/// VIỆC CẦN LÀM:
///   1. Đi qua từng giá trong `prices`.
///   2. Gọi `rule(giá)` để được giá mới.
///   3. Gom các giá mới thành `Vec` (giữ thứ tự) và trả về.
///
/// VÍ DỤ: `apply_to_all(&[100, 200], |p| p * 2)` → `[200, 400]`
///
/// TEST: `apply_uses_the_rule_on_every_price`
/// GỢI Ý API: `.iter()`, `.map(|&p| rule(p))`, `.collect()`
pub fn apply_to_all(prices: &[u64], rule: impl Fn(u64) -> u64) -> Vec<u64> {
    // todo!()
    prices.iter().map(|price| rule(*price)).collect()
}

/// MỤC ĐÍCH: **tạo ra** một quy tắc giảm giá. Hàm này trả về một closure.
///
/// VIỆC CẦN LÀM:
///   Viết công thức trong thân closure đã có sẵn bên dưới (chỗ `todo!`):
///   giá sau khi giảm `percent` phần trăm, làm tròn xuống: `price - price * percent / 100`.
///   Nếu `percent > 100` thì coi như 100 (giá không âm, kết quả là 0).
///
/// VỀ `move`: closure mang biến `percent` theo. Hàm `percent_off` kết thúc thì biến
///   `percent` của hàm biến mất, nên closure phải **lấy luôn** bản của nó (`move`).
///   Thử xóa chữ `move` sau khi làm xong: compiler báo gì? (ghi vào báo cáo, rồi trả lại)
///
/// VÍ DỤ: `percent_off(10)(50_000)` → `45_000`;  `percent_off(150)(50_000)` → `0`
///
/// TEST: `percent_off_makes_a_discount_rule`, `percent_off_never_goes_negative`
pub fn percent_off(percent: u64) -> impl Fn(u64) -> u64 {
    let percent = percent.min(100);
    move |price: u64| -> u64 { price - price * percent / 100 }
}

/// MỤC ĐÍCH: thử một thao tác có thể lỗi tạm thời (gọi mạng, đọc file) tối đa `max_attempts` lần.
///
/// VIỆC CẦN LÀM:
///   1. Gọi `op(1)`, `op(2)`, ... (số lần thử, đếm từ 1). Dừng ở lần thứ `max_attempts`.
///   2. Lần nào trả `Ok(v)` thì **dừng ngay** và trả `Ok(v)` (không gọi thêm lần nào).
///   3. Nếu mọi lần đều `Err`, trả `Err` của **lần cuối cùng**.
///   4. `max_attempts == 0` thì vẫn thử **một** lần (coi như 1).
///
/// VỀ `FnMut`: `op` được gọi nhiều lần và được phép sửa biến bên ngoài (ví dụ test đếm
///   số lần bị gọi), nên kiểu là `FnMut`, và tham số phải khai báo `mut op`.
///
/// VÍ DỤ:
///   - op lỗi ở lần 1, 2, thành công ở lần 3; max = 5 → `Ok`, op được gọi đúng 3 lần.
///   - op luôn lỗi; max = 3 → `Err("lỗi lần 3")`, op được gọi đúng 3 lần.
///
/// TEST: `retry_stops_at_the_first_success`, `retry_returns_the_last_error`,
///       `retry_tries_at_least_once`
/// GỢI Ý: được dùng vòng `for attempt in 1..=n { ... }` cho bài này. Hoặc tìm hiểu
///   `let mut last = op(1);` rồi vòng lặp từ 2. Cẩn thận: Rust buộc biến được gán
///   trước khi dùng, nên phải nghĩ "nếu vòng lặp chạy 0 lần thì trả gì?".
pub fn retry<T, E>(max_attempts: u32, mut op: impl FnMut(u32) -> Result<T, E>) -> Result<T, E> {
    let limit = max_attempts.max(1);
    let mut last = op(1);

    for attempt in 2..=limit {
        if last.is_ok() {
            return last;
        }
        last = op(attempt)
    }
    last
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apply_uses_the_rule_on_every_price() {
        assert_eq!(
            apply_to_all(&[100, 200, 300], |p| p * 2),
            vec![200, 400, 600]
        );
        let fee = 5;
        assert_eq!(apply_to_all(&[100], |p| p + fee), vec![105]); // closure mang theo `fee`
        assert_eq!(apply_to_all(&[], |p| p), Vec::<u64>::new());
    }

    #[test]
    fn percent_off_makes_a_discount_rule() {
        let ten = percent_off(10);
        assert_eq!(ten(50_000), 45_000);
        assert_eq!(ten(999), 900); // 999 - 99 (99,9 làm tròn xuống)
        assert_eq!(apply_to_all(&[100, 200], percent_off(50)), vec![50, 100]);
    }

    #[test]
    fn percent_off_never_goes_negative() {
        assert_eq!(percent_off(100)(50_000), 0);
        assert_eq!(percent_off(150)(50_000), 0);
    }

    #[test]
    fn retry_stops_at_the_first_success() {
        let mut calls = 0;
        let result: Result<&str, String> = retry(5, |attempt| {
            calls += 1; // closure sửa biến bên ngoài: đây là lý do cần FnMut
            if attempt < 3 {
                Err(format!("lỗi lần {attempt}"))
            } else {
                Ok("xong")
            }
        });
        assert_eq!(result, Ok("xong"));
        assert_eq!(calls, 3, "không được gọi thêm sau lần thành công");
    }

    #[test]
    fn retry_returns_the_last_error() {
        let mut calls = 0;
        let result: Result<(), String> = retry(3, |attempt| {
            calls += 1;
            Err(format!("lỗi lần {attempt}"))
        });
        assert_eq!(result, Err("lỗi lần 3".to_string()));
        assert_eq!(calls, 3);
    }

    #[test]
    fn retry_tries_at_least_once() {
        let mut calls = 0;
        let result: Result<u32, ()> = retry(0, |attempt| {
            calls += 1;
            Ok(attempt)
        });
        assert_eq!(result, Ok(1));
        assert_eq!(calls, 1);
    }
}
