//! Bài 1. Channel: các task nói chuyện với nhau bằng tin nhắn.
//!
//! | Kênh                       | Gửi        | Nhận    | Dùng khi                                     |
//! |----------------------------|------------|---------|----------------------------------------------|
//! | `mpsc::channel(n)`         | nhiều bên  | một bên | Hàng đợi việc. Đầy `n` thì người gửi **chờ** |
//! | `oneshot::channel()`       | một lần    | một lần | Trả lời cho đúng một câu hỏi                 |
//! | `watch::channel(v)`        | một bên    | nhiều bên | Một giá trị mọi người cùng theo dõi (cờ "đang tắt") |
//!
//! Ngày 7 dùng `std::sync::mpsc` (cho thread). Hôm nay dùng `tokio::sync::mpsc` (cho task):
//! `send(...).await`, `recv().await`.
//!
//! THỨ TỰ LÀM:
//!   1. `sum_from_producers`: cargo test producers
//!   2. `spawn_counter`, `get`: cargo test counter
//!
//!   Cuối cùng: cargo test channels

use tokio::sync::{mpsc, oneshot};
use tokio::task::JoinHandle;

/// MỤC ĐÍCH: `producers` task cùng gửi số vào **một** channel; một bên nhận cộng tổng.
/// Task thứ `p` (đếm từ 0) gửi các số `1, 2, ..., per_producer`.
///
/// VIỆC CẦN LÀM:
///   1. Channel có giới hạn 16 tin: `let (tx, mut rx) = mpsc::channel::<u64>(16);`
///   2. Lặp `producers` lần: `let tx = tx.clone();` rồi
///      `tokio::spawn(async move { for n in 1..=per_producer { tx.send(n).await.unwrap(); } });`
///   3. `drop(tx);` (giống Ngày 7: quên thì `recv` chờ mãi).
///   4. `let mut total = 0; while let Some(n) = rx.recv().await { total += n; }` rồi trả `total`.
///
/// VỀ GIỚI HẠN 16: channel đầy thì `send(...).await` **chờ** tới khi bên nhận lấy bớt.
///   Bên gửi nhanh không làm đầy bộ nhớ khi bên nhận chậm (gọi là backpressure). Channel
///   không giới hạn (`unbounded_channel`) thì không có điều này: hàng đợi phình mãi.
///
/// VÍ DỤ: 3 task, mỗi task gửi 1..=4 → 3 × (1+2+3+4) = 30
///
/// TEST: `producers_send_everything_through_a_small_channel`
pub async fn sum_from_producers(producers: usize, per_producer: u64) -> u64 {
    let (tx, mut rx) = mpsc::channel::<u64>(16);
    for _ in 0..producers {
        let tx = tx.clone();
        tokio::spawn(async move {
            for n in 1..=per_producer {
                tx.send(n).await.unwrap();
            }
        });
    }
    drop(tx);
    let mut total = 0;
    while let Some(n) = rx.recv().await {
        total += n;
    }
    total
}

/// Lệnh gửi tới task đếm.
#[derive(Debug)]
pub enum Command {
    /// Cộng thêm một số.
    Add(u64),
    /// Hỏi tổng hiện tại; câu trả lời gửi về qua `oneshot`.
    Get(oneshot::Sender<u64>),
}

/// MỤC ĐÍCH: tạo một "actor": một task **duy nhất** giữ tổng, các task khác gửi lệnh tới nó.
/// Không cần `Mutex`: chỉ một task chạm vào `total`, nên không bao giờ có hai bên cùng sửa.
///
/// VIỆC CẦN LÀM:
///   1. `let (tx, mut rx) = mpsc::channel::<Command>(32);`
///   2. Tạo task giữ tổng:
///      ```text
///      let handle = tokio::spawn(async move {
///          let mut total = 0u64;
///          while let Some(cmd) = rx.recv().await {
///              match cmd {
///                  Command::Add(n) => total += n,
///                  Command::Get(reply) => { let _ = reply.send(total); }
///              }
///          }
///          total   // mọi Sender đã bị hủy: task kết thúc, trả tổng cuối
///      });
///      ```
///      (`let _ = reply.send(...)`: bên hỏi có thể đã bỏ đi; không sao, bỏ qua.)
///   3. Trả `(tx, handle)`.
///
/// TEST: `the_counter_actor_adds_and_answers`, `the_counter_stops_when_every_sender_is_gone`
pub fn spawn_counter() -> (mpsc::Sender<Command>, JoinHandle<u64>) {
    let (tx, mut rx) = mpsc::channel::<Command>(32);
    let handle = tokio::spawn(async move {
        let mut total = 0u64;
        while let Some(cmd) = rx.recv().await {
            match cmd {
                Command::Add(n) => total += n,
                Command::Get(sender) => {
                    let _ = sender.send(total);
                }
            }
        }
        total
    });
    (tx, handle)
}

/// MỤC ĐÍCH: hỏi task đếm tổng hiện tại. `None` nếu task đếm đã dừng.
///
/// VIỆC CẦN LÀM:
///   1. `let (reply_tx, reply_rx) = oneshot::channel();`
///   2. Gửi câu hỏi: `counter.send(Command::Get(reply_tx)).await.ok()?;`
///      (`send` lỗi khi task đếm đã dừng; `.ok()?` đổi lỗi đó thành `None`.)
///   3. Chờ trả lời: `reply_rx.await.ok()`.
///
/// TEST: `the_counter_actor_adds_and_answers`
pub async fn get(counter: &mpsc::Sender<Command>) -> Option<u64> {
    let (reply_tx, reply_rx) = oneshot::channel();
    counter.send(Command::Get(reply_tx)).await.ok()?;
    reply_rx.await.ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn producers_send_everything_through_a_small_channel() {
        assert_eq!(sum_from_producers(3, 4).await, 30);
        // 20 task × 1000 số: nhiều hơn hẳn 16 chỗ của channel, vẫn không mất số nào.
        assert_eq!(sum_from_producers(20, 1000).await, 20 * 500_500);
        assert_eq!(sum_from_producers(0, 10).await, 0);
    }

    #[tokio::test]
    async fn the_counter_actor_adds_and_answers() {
        let (counter, _handle) = spawn_counter();
        assert_eq!(get(&counter).await, Some(0));
        let mut tasks = tokio::task::JoinSet::new();
        for _ in 0..10 {
            let c = counter.clone();
            tasks.spawn(async move {
                for _ in 0..100 {
                    c.send(Command::Add(1)).await.unwrap();
                }
            });
        }
        while let Some(r) = tasks.join_next().await {
            r.unwrap();
        }
        assert_eq!(get(&counter).await, Some(1000));
    }

    #[tokio::test]
    async fn the_counter_stops_when_every_sender_is_gone() {
        let (counter, handle) = spawn_counter();
        counter.send(Command::Add(7)).await.unwrap();
        drop(counter);
        assert_eq!(handle.await.unwrap(), 7);
    }
}
