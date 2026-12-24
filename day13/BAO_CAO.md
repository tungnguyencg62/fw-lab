# Ngày 13: báo cáo
Bắt đầu: hh:mm    Kết thúc: hh:mm

## Bài 1 (isolate.rs)
- Chưa có `handle.abort()`: test `a_timed_out_job_stops_for_real` báo gì? Trên production, chuyện đó nghĩa là gì?
thread 'isolate::tests::a_timed_out_job_stops_for_real' (17447) panicked at src/isolate.rs:126:9:
job đã bị báo hết giờ nhưng vẫn chạy tiếp và ghi vào log
Trên production, đó là lỗi "job bị báo hết giờ, được chạy lại, và email được gửi hai lần

## Bài 2 (pool.rs)
- Đổi `concurrency` trong test `concurrency_limits...` từ 2 thành 4: thời gian đo được là bao nhiêu? Vì sao?
assertion `left == right` failed
  left: 100ms
 right: 200ms
4 job, mỗi job cần 100ms để chạy xong,4 slot (concurrency = 4)
Vì chúng chạy song song, thời gian tổng cộng để hoàn thành sẽ bằng thời gian của job chạy lâu nhất, tức là 100ms.

## Bài 3: đọc code tắt của framework (30 phút, không viết code)
Mở `rust-backend-framework/crates/kernel/src/shutdown.rs` và `server.rs`. Trả lời:
1. Nhấn Ctrl-C **lần đầu** thì chuyện gì xảy ra? **Lần thứ hai**?
2. Ngoài Ctrl-C, `signal()` còn chờ tín hiệu nào? Ai gửi tín hiệu đó khi chạy bằng Docker?
3. Trong `serve`, có hai lần chờ server: một trong `select!`, một trong `timeout(grace, ...)`. Mỗi lần chờ để làm gì?
4. Hết `grace` mà vẫn còn request đang chạy thì sao?

Lần thứ nhất signal().await đầu tiên bắt được tín hiệu Ctrl+C và hoàn thành.Hệ thống in log: "shutting down gracefully, send the signal again to force exit". gọi token.cancel(); -> shutdown.cancelled().await

Lần thứ hai signal().await thứ hai (đang chạy chờ đợi sau khi token.cancel()) bắt được tín hiệu Ctrl+C tiếp theo, in log cảnh báo: "second signal received, exiting immediately". std::process::exit(130) lệnh tắt ngay lập tức

Tín hiệu chờ thêm: SIGTERM xử lý việc lắng nghe tokio::signal::unix::SignalKind::terminate()
Khi chạy lệnh docker stop <tên_container>, Docker daemon sẽ gửi tín hiệu SIGTERM đến tiến trình chính (PID 1) bên trong container

Trong serve
Lần chờ 1: Trong tokio::select! Duy trì server chạy và lắng nghe
    1 Server tự dừng vì lỗi hoặc lý do nội bộ 
    2 Có tín hiệu tắt máy từ bên ngoài
Lần chờ 2: Trong tokio::time::timeout Sau khi shutdown.cancelled() được kích hoạt, Axum đã ngừng nhận kết nối mới .Lần chờ này là để chờ các request đang xử lý dở hoàn thành. Tuy nhiên, nó đặt ra một giới hạn thời gian tối đa

Hết grace mà vẫn còn request đang chạy thì tất cả các kết nối (connections) và request đang chạy dở sẽ bị cắt đứt ngay lập tức.

## Tự phá test (phá **code**, ít nhất 1)
| Test | Đã phá chỗ nào trong code | Thông báo lỗi |
|---|---|---|
| | | |
trong hàm run_pool, tôi xóa drop(permit);
thread 'pool::tests::cancel_stops_starting_new_jobs' (52345) panicked at src/pool.rs:209:9:
assertion `left == right` failed
  left: [1, 2, 3, 4, 5, 6]
 right: [1, 2, 3, 4]

---- pool::tests::concurrency_limits_jobs_running_at_once stdout ----

thread 'pool::tests::concurrency_limits_jobs_running_at_once' (52346) panicked at src/pool.rs:163:9:
assertion `left == right` failed
  left: 100ms
 right: 200ms

---- pool::tests::zero_concurrency_means_one stdout ----

thread 'pool::tests::zero_concurrency_means_one' (52347) panicked at src/pool.rs:172:9:
assertion `left == right` failed
  left: 100ms
 right: 300ms

## Gợi ý đã dùng
-
