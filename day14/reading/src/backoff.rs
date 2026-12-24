//! Bài 1. Chờ lâu dần khi lỗi liên tiếp (exponential backoff).
//!
//! Worker hỏi database "có job nào không?" mỗi 500 ms. Database chết thì mỗi lần hỏi đều lỗi.
//! Hỏi tiếp mỗi 500 ms thì log đầy lỗi và database vừa sống lại bị dồn dập. Cách chữa: lỗi
//! lần 1 chờ 500 ms, lần 2 chờ 1 s, lần 3 chờ 2 s... gấp đôi mỗi lần, tối đa 10 giây.
//! Thành công một lần thì đếm lại từ 0 (framework: `errors = 0;` trong `Worker::run`).
//!
//! Chạy: cargo test backoff

use std::time::Duration;

/// Thời gian chờ tối đa.
pub const MAX_ERROR_BACKOFF: Duration = Duration::from_secs(10);

/// MỤC ĐÍCH: thời gian chờ sau `errors` lỗi liên tiếp.
///
/// VIỆC CẦN LÀM:
///   1. Hệ số `factor = 2^(errors - 1)`, với `errors` đếm từ 1. `errors == 0` coi như 1.
///   2. Để không tràn số, giới hạn số mũ ở 5 (hệ số tối đa 32): 32 × 500 ms đã vượt 10 s.
///   3. Kết quả = `base * factor`, nhưng không vượt `MAX_ERROR_BACKOFF`.
///
/// VÍ DỤ (base = 500 ms): errors 1 → 500 ms, 2 → 1 s, 3 → 2 s, 4 → 4 s, 5 → 8 s, 6 → 10 s,
///   1000 → 10 s, `u32::MAX` → 10 s (không panic).
///
/// VỀ TRÀN SỐ: `2u32.pow(errors - 1)` với `errors = 40` tràn `u32`: bản debug panic, bản
///   release ra số sai (Ngày 6). Vì vậy phải giới hạn số mũ **trước** khi tính lũy thừa.
///   `errors - 1` với `errors = 0` cũng tràn: dùng `saturating_sub`.
///
/// GỢI Ý API: `errors.saturating_sub(1).min(5)`, `1u32 << số_mũ` (dịch bit trái = nhân 2
///   số_mũ lần) hoặc `2u32.pow(số_mũ)`, `Duration * u32`, `.min(MAX_ERROR_BACKOFF)`.
///
/// TEST: `backoff_doubles_up_to_ten_seconds`, `backoff_never_overflows`
pub fn error_backoff(base: Duration, errors: u32) -> Duration {
    let exponent = errors.saturating_sub(1).min(5);

    let factor = 1u32 << exponent;

    let calculated_backoff = base * factor;

    calculated_backoff.min(MAX_ERROR_BACKOFF)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backoff_doubles_up_to_ten_seconds() {
        let base = Duration::from_millis(500);
        let ms: Vec<u128> = (1..=7)
            .map(|n| error_backoff(base, n).as_millis())
            .collect();
        // Cùng con số với test của framework (`claim_error_backoff_grows_to_ten_seconds`).
        assert_eq!(ms, [500, 1000, 2000, 4000, 8000, 10000, 10000]);
    }

    #[test]
    fn backoff_never_overflows() {
        let base = Duration::from_millis(500);
        assert_eq!(error_backoff(base, 0), base);
        assert_eq!(error_backoff(base, 40), MAX_ERROR_BACKOFF);
        assert_eq!(error_backoff(base, u32::MAX), MAX_ERROR_BACKOFF);
        // Base nhỏ: hệ số dừng ở 32, không tăng mãi.
        assert_eq!(
            error_backoff(Duration::from_millis(10), 100),
            Duration::from_millis(320)
        );
    }
}
