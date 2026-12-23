# Ngày 12: báo cáo
Bắt đầu: hh:mm    Kết thúc: hh:mm

## Bài 1 (channels.rs)
- Actor và `Arc<Mutex<_>>` đều cho nhiều task dùng chung một tổng. Khác nhau ở đâu?
Actor tránh race condition

## Bài 2 (select.rs)
- Bỏ `biased;`, chạy `cargo test stop_wins`: thất bại ở lần lặp thứ mấy? Vì sao test phải lặp 50 lần?
Không thể dự đoán được. Nó có thể fail ở lần thứ 1, lần thứ 3, lần thứ 47
Để khuếch đại xác suất phát hiện lỗi

## Bài 3 (worker.rs)
- `cargo run --example worker`, nhấn Ctrl-C lúc job dài đang chạy: in ra gì?
done:     [1]
requeued: [2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20]
- Vì sao job bị bỏ dở phải được trả lại hàng đợi, không được bỏ đi?
vì việc chưa được xử lý, trả lại hàng đợi xử lý tiếp, không bỏ sót

## Tự phá test (bắt buộc, ít nhất 1)
Phá **code** (không sửa test), ví dụ bỏ bước 5 của `run_worker`.
| Test | Đã phá chỗ nào trong code | Thông báo lỗi |
|---|---|---|
| | | |
bỏ bước 5 của `run_worker` 
// while let Ok(job) = jobs.try_recv() {
    //     report.requeued.push(job.id);
    // }
    thread 'worker::tests::a_job_past_the_grace_period_is_requeued' (53119) panicked at src/worker.rs:204:9:
assertion `left == right` failed
  left: [1]
 right: [1, 2]
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- worker::tests::a_running_job_finishes_within_the_grace_period stdout ----

thread 'worker::tests::a_running_job_finishes_within_the_grace_period' (53120) panicked at src/worker.rs:193:9:
assertion `left == right` failed
  left: []
 right: [2]

---- worker::tests::jobs_not_started_are_never_lost stdout ----

thread 'worker::tests::jobs_not_started_are_never_lost' (53121) panicked at src/worker.rs:216:9:
assertion `left == right` failed
  left: []
 right: [3, 4, 5]
## Gợi ý đã dùng
-
