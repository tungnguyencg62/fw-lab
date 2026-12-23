//! Bài 2. `tokio::select!`: chờ nhiều việc cùng lúc, lấy việc xong trước.
//!
//! ```text
//! tokio::select! {
//!     msg = rx.recv() => { /* có tin nhắn trước */ }
//!     _ = sleep(1s)   => { /* hết 1 giây trước */ }
//! }
//! ```
//!
//! Khi một nhánh xong, các nhánh còn lại bị **hủy** (future bị bỏ, phần còn lại không chạy).
//! Vì vậy chỉ đặt vào `select!` những việc mà hủy giữa chừng **không làm mất gì**:
//! - `rx.recv()`: an toàn. Bị hủy trước khi nhận thì tin nhắn vẫn nằm trong channel.
//! - `sleep`, `watch::Receiver::wait_for`: an toàn.
//! - Một hàm tự viết đang ghi dở dữ liệu: **không** an toàn (ghi được một nửa thì bị hủy).
//!
//! Tài liệu của tokio ghi rõ method nào an toàn khi bị hủy ("cancel safety").
//!
//! `biased;` ở đầu `select!`: xét các nhánh **theo thứ tự viết**, thay vì ngẫu nhiên.
//! Dùng khi một nhánh phải được ưu tiên, ví dụ "đang tắt" phải thắng "có việc mới".
//!
//! THỨ TỰ LÀM:
//!   1. Đọc `stopped` (đã viết sẵn)
//!   2. `recv_until_stopped`: cargo test recv_until
//!
//!   Cuối cùng: cargo test select

use tokio::sync::{mpsc, watch};

/// Chờ tới khi cờ `stop` được bật (`true`). ĐÃ VIẾT SẴN, Bài 3 cũng dùng.
///
/// - Cờ đã là `true` từ trước: trả về ngay.
/// - Bên gửi cờ bị hủy mà cờ chưa bật: không bao giờ tắt nữa, nên chờ mãi
///   (`std::future::pending`: một future không bao giờ xong).
pub async fn stopped(stop: &mut watch::Receiver<bool>) {
    if stop.wait_for(|is_stopped| *is_stopped).await.is_err() {
        std::future::pending::<()>().await;
    }
}

/// MỤC ĐÍCH: lấy tin nhắn kế tiếp, trừ khi đang tắt.
///
/// VIỆC CẦN LÀM: một `tokio::select!` có `biased;` và hai nhánh, **đúng thứ tự này**:
///   ```text
///   tokio::select! {
///       biased;
///       _ = stopped(stop) => None,
///       msg = rx.recv() => msg,
///   }
///   ```
///   - Đang tắt → `None`, **kể cả khi** channel còn tin nhắn (nhờ `biased;` và thứ tự).
///   - Có tin nhắn → `Some(tin)`.
///   - Channel đóng (mọi Sender bị hủy) và không còn tin → `rx.recv()` trả `None`.
///
/// Thử bỏ `biased;` sau khi xong: không có `biased;` thì `select!` chọn **ngẫu nhiên** giữa
///   các nhánh đã sẵn sàng, nên mỗi lần gọi có khoảng một nửa khả năng trả tin nhắn thay vì
///   `None`. Test `stop_wins_over_a_waiting_message` lặp 50 lần chính vì vậy: một test chỉ
///   thử một lần sẽ qua khoảng một nửa số lần chạy, và lỗi lọt ra production. Lỗi "thỉnh
///   thoảng" là loại khó tìm nhất. Chạy `cargo test stop_wins` để thấy, rồi trả `biased;` lại.
///
/// TEST: `recv_until_stopped_returns_messages`, `stop_wins_over_a_waiting_message`,
///       `a_closed_channel_gives_none`
pub async fn recv_until_stopped(
    rx: &mut mpsc::Receiver<u64>,
    stop: &mut watch::Receiver<bool>,
) -> Option<u64> {
    tokio::select! {
        biased;
        _ = stopped(stop) => None,
        msg = rx.recv() => msg
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn recv_until_stopped_returns_messages() {
        let (tx, mut rx) = mpsc::channel(4);
        let (_stop_tx, mut stop) = watch::channel(false);
        tx.send(1).await.unwrap();
        tx.send(2).await.unwrap();
        assert_eq!(recv_until_stopped(&mut rx, &mut stop).await, Some(1));
        assert_eq!(recv_until_stopped(&mut rx, &mut stop).await, Some(2));
    }

    #[tokio::test]
    async fn stop_wins_over_a_waiting_message() {
        for _ in 0..50 {
            let (tx, mut rx) = mpsc::channel(4);
            let (stop_tx, mut stop) = watch::channel(false);
            tx.send(1).await.unwrap();
            stop_tx.send(true).unwrap();
            assert_eq!(recv_until_stopped(&mut rx, &mut stop).await, None);
            // Tin nhắn không bị mất: vẫn nằm trong channel.
            assert_eq!(rx.try_recv(), Ok(1));
        }
    }

    #[tokio::test]
    async fn a_closed_channel_gives_none() {
        let (tx, mut rx) = mpsc::channel::<u64>(4);
        let (_stop_tx, mut stop) = watch::channel(false);
        drop(tx);
        assert_eq!(recv_until_stopped(&mut rx, &mut stop).await, None);
    }
}
