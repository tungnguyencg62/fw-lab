//! Bài 1. `async`, `.await`, tuần tự và đồng thời.
//!
//! Ngày 7 dùng thread: mỗi việc một thread của hệ điều hành (tốn khoảng vài MB bộ nhớ mỗi
//! thread). Một server có 10.000 kết nối, phần lớn thời gian chỉ **chờ** (chờ database,
//! chờ mạng). Async giải quyết việc này: một **task** tốn vài trăm byte; trong lúc một task
//! chờ, vài thread của tokio chạy task khác. Axum, sqlx, redis của framework đều là async.
//!
//! | Viết                     | Nghĩa                                                         |
//! |--------------------------|---------------------------------------------------------------|
//! | `async fn f() -> T`      | Gọi `f()` **chưa chạy gì**, chỉ tạo ra một "future" (việc sẽ làm) |
//! | `f().await`              | Chạy future tới khi xong; trong lúc chờ, nhường cho task khác  |
//! | `tokio::spawn(fut)`      | Giao future cho tokio chạy **song song**, trả `JoinHandle`     |
//! | `handle.await`           | Chờ task đó xong, nhận `Result<T, JoinError>` (lỗi khi task panic) |
//!
//! Test của bài này chạy với `#[tokio::test(start_paused = true)]`: đồng hồ của tokio đứng
//! yên và **tự tua nhanh** khi mọi task đều đang chờ. `sleep(100 ms)` xong ngay lập tức, nhưng
//! `tokio::time::Instant` vẫn thấy đúng 100 ms đã trôi qua. Đó là `FakeClock` của Ngày 5, có
//! sẵn trong tokio. Nhờ vậy test đo được thời gian chính xác mà không phải chờ thật.
//!
//! THỨ TỰ LÀM:
//!   1. `total_sequential`: cargo test sequential
//!   2. `total_concurrent`: cargo test concurrent
//!   3. `price_with_timeout`: cargo test timeout
//!
//!   Cuối cùng: cargo test basics

use std::time::Duration;

use tokio::task::JoinSet;
use tokio::time::sleep;

/// Giá của một sản phẩm, giả lập một lần gọi API chậm 100 ms. ĐÃ VIẾT SẴN.
/// Giá = id × 1.000. Sản phẩm 0 "bị treo": chờ 1 giờ.
pub async fn fetch_price(id: u64) -> u64 {
    if id == 0 {
        sleep(Duration::from_secs(3600)).await;
    }
    sleep(Duration::from_millis(100)).await;
    id * 1_000
}

/// MỤC ĐÍCH: tổng giá, gọi **lần lượt** từng sản phẩm.
///
/// VIỆC CẦN LÀM:
///   1. `let mut total = 0;`
///   2. Với mỗi `id` trong `ids`: `total += fetch_price(*id).await;`
///   3. Trả `total`.
///
/// Gọi xong cái này mới gọi cái sau: 3 sản phẩm × 100 ms = **300 ms**.
///
/// TEST: `sequential_takes_the_sum_of_the_waits`
pub async fn total_sequential(ids: &[u64]) -> u64 {
    let mut total = 0;
    for i in ids.iter() {
        total += fetch_price(*i).await;
    }
    total
}

/// MỤC ĐÍCH: tổng giá, gọi mọi sản phẩm **cùng lúc**.
///
/// VIỆC CẦN LÀM:
///   1. `let mut set = JoinSet::new();`
///   2. Với mỗi `id` trong `ids`: `set.spawn(fetch_price(*id));`
///      (`JoinSet` là một nhóm task; `spawn` giao task cho tokio chạy ngay.)
///   3. Lấy kết quả từng task khi nó xong:
///      ```text
///      let mut total = 0;
///      while let Some(result) = set.join_next().await {
///          total += result.expect("fetch_price does not panic");
///      }
///      ```
///   4. Trả `total`.
///
/// Mọi lần gọi chờ cùng lúc: 3 sản phẩm vẫn chỉ mất **100 ms**.
///
/// VÌ SAO `*id`: task chạy độc lập, có thể lâu hơn hàm này, nên không được mượn `ids`;
///   `*id` chép số `u64` vào task (`tokio::spawn` đòi `'static`, giống `thread::spawn` Ngày 7).
///
/// TEST: `concurrent_takes_the_longest_wait_only`
pub async fn total_concurrent(ids: &[u64]) -> u64 {
    let mut set = JoinSet::new();

    for i in ids.iter() {
        set.spawn(fetch_price(*i));
    }
    let mut total = 0;
    while let Some(result) = set.join_next().await {
        total += result.expect("fetch_price does not panic");
    }
    total
}

/// Lỗi khi quá thời gian chờ.
#[derive(Debug, PartialEq, Eq)]
pub struct TimedOut;

/// MỤC ĐÍCH: giá của một sản phẩm, nhưng không chờ quá `limit`.
///
/// VIỆC CẦN LÀM:
///   1. `tokio::time::timeout(limit, fetch_price(id)).await` trả:
///      - `Ok(giá)` nếu xong kịp,
///      - `Err(Elapsed)` nếu quá hạn (future bị **hủy**: phần còn lại không bao giờ chạy).
///   2. Đổi lỗi `Elapsed` thành `TimedOut`: `.map_err(|_| TimedOut)`.
///
/// VÌ SAO QUAN TRỌNG: mọi lần gọi ra ngoài (database, Redis, API khác) phải có giới hạn
///   thời gian. Không có thì một dịch vụ treo làm request treo theo, mãi mãi. Framework
///   bọc mọi lệnh Redis trong `tokio::time::timeout` (`crates/kernel/src/redis.rs`, `run`).
///
/// TEST: `timeout_returns_the_price_in_time`, `timeout_gives_up_on_a_hung_call`
pub async fn price_with_timeout(id: u64, limit: Duration) -> Result<u64, TimedOut> {
    tokio::time::timeout(limit, fetch_price(id))
        .await
        .map_err(|_| TimedOut)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::time::Instant;

    #[tokio::test(start_paused = true)]
    async fn sequential_takes_the_sum_of_the_waits() {
        let start = Instant::now();
        assert_eq!(total_sequential(&[1, 2, 3]).await, 6_000);
        assert_eq!(start.elapsed(), Duration::from_millis(300));
    }

    #[tokio::test(start_paused = true)]
    async fn concurrent_takes_the_longest_wait_only() {
        let start = Instant::now();
        assert_eq!(total_concurrent(&[1, 2, 3]).await, 6_000);
        assert_eq!(start.elapsed(), Duration::from_millis(100));
        assert_eq!(total_concurrent(&[]).await, 0);
    }

    #[tokio::test(start_paused = true)]
    async fn timeout_returns_the_price_in_time() {
        assert_eq!(
            price_with_timeout(5, Duration::from_millis(500)).await,
            Ok(5_000)
        );
    }

    #[tokio::test(start_paused = true)]
    async fn timeout_gives_up_on_a_hung_call() {
        let start = Instant::now();
        assert_eq!(
            price_with_timeout(0, Duration::from_millis(500)).await,
            Err(TimedOut)
        );
        // Bỏ cuộc đúng ở 500 ms, không chờ 1 giờ.
        assert_eq!(start.elapsed(), Duration::from_millis(500));
    }

    #[tokio::test(start_paused = true)]
    async fn calling_an_async_fn_does_nothing_until_awaited() {
        // Bài đọc. `fetch_price(1)` chỉ tạo future, chưa chạy: đồng hồ không đổi.
        let start = Instant::now();
        let future = fetch_price(1);
        assert_eq!(start.elapsed(), Duration::ZERO);
        assert_eq!(future.await, 1_000);
        assert_eq!(start.elapsed(), Duration::from_millis(100));
    }
}
