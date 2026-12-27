# Ngày 15: báo cáo
Bắt đầu: hh:mm    Kết thúc: hh:mm

## Kết quả
| Mảnh | Xong? | Thời gian | Chỗ khó nhất |
|---|---|---|---|
| 1 guard.rs | | | |
| 2 supervise.rs | | | |
| 3 worker.rs (vòng lặp) | | | |
| 3 worker.rs (tắt êm) | | | |

Số test hiển thị qua: ___9 / 9

## Lỗi compiler gặp nhiều nhất (mã lỗi)
-

## Tự phá code (phá hai chỗ, không sửa test)
| Đã phá chỗ nào trong code | Test nào thất bại | Thông báo lỗi |
|---|---|---|
| | | |
| | | |
đây là 1 lỗi mà tôi mắc phải use std::time::Instant; thay vì use tokio::time::Instant;
 ---- worker::tests::a_result_that_arrives_after_the_lease_was_taken_is_ignored stdout ----

thread 'worker::tests::a_result_that_arrives_after_the_lease_was_taken_is_ignored' (86254) panicked at src/worker.rs:378:9:
kết quả muộn của A đã ghi đè trạng thái: Done

---- worker::tests::a_dead_worker_is_recovered_by_the_lease stdout ----

thread 'worker::tests::a_dead_worker_is_recovered_by_the_lease' (86251) panicked at src/worker.rs:144:14:
quá 120 giây (ảo) mà job chưa xong: worker không làm xong việc: Elapsed(())

## Sáu câu tổng kết Giai đoạn 2 (không nhìn lại tài liệu)
1.`timeout` hết giờ thì task có bị dừng không? KHÔNG. tokio::time::timeout chỉ dừng việc chờ đợi (waiting), nó không hủy task đang chạy
Cái gì dừng nó? AbortOnDrop
2.`let _abort = AbortOnDrop(..)` Biến này sẽ sống đến cuối scope và `let _ = AbortOnDrop(..)` đánh giá biểu thức này, rồi hủy bỏ kết quả ngay lập tức

3.`select!` không có `biased;` có thể gây lỗi gì?  Tokio sẽ đánh giá (poll) các nhánh của select! theo thứ tự ngẫu nhiên. Nếu nhiều nhánh cùng "sẵn sàng" (ready) tại một thời điểm, bạn không thể đoán được nhánh nào sẽ thắng.
Nếu lệnh tắt máy (cancelled) và việc có vé trống (acquire_owned) xảy ra cùng một lúc, select! có 50% cơ hội chọn Nhánh 2
4.Vì sao không được giữ `std::sync::MutexGuard` qua `.await`?Vi phạm trait Send: std::sync::MutexGuard không implement trait Send,Nguy cơ Deadlock
5.Worker bị `kill -9` giữa lúc chạy job: job ra sao, sau bao lâu thì chạy lại, vì sao?
Job vẫn nằm trong Database ở trạng thái Running
Tối đa là lease_duration + reap_interval
kill -9 giết tiến trình ngay lập tức, không cho chạy bất kỳ code dọn dẹp nào (release hay mark_failed)
6.Dù đã có `AbortOnDrop`, lease và timeout, vì sao job vẫn phải idempotent?Vì Framework không thể bảo vệ bạn khỏi 100% các lỗi của hệ thống, đặc biệt là kịch bản (Worker bị đóng băng, không chết)

at-least-once: Hệ thống đảm bảo rằng một công việc (job) hoặc tin nhắn (message) sẽ luôn luôn được xử lý, nhưng nó có thể bị xử lý nhiều hơn 1 lần (trùng lặp). Nó tuyệt đối không bao giờ bị "mất"

## So với Ngày 14b
- Phần nào viết được mà không cần nhìn lại:
- Phần nào phải mở lại code của Ngày 12–14:
- Phần nào vẫn chưa chắc:
cơ bản tôi đã nắm được worker, tuy chưa phải là nhuần nhuyễn, nhưng đã hiểu logic phía sau là gì.