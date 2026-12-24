# Ngày 14: báo cáo
Bắt đầu: hh:mm    Kết thúc: hh:mm

## Bài code
- Bài 2: thử đổi `let _abort = ...` thành `let _ = ...`: test nào thất bại, vì sao?
finishing_normally_keeps_the_result
giá trị bị hủy **ngay lập tức**, task con bị dừng luôn

- So với bản trong `worker.rs`: bạn viết khác ở đâu?
Hủy task: tôi viết Gọi handle.abort() tường minh trong nhánh Err(_) của match
        Framework Dùng struct AbortOnDrop (cài đặt trait Drop).
Chờ slot : tôi viết acquire_owned().await
        Framework try_acquire_owned()

## Trả lời DOC_HIEU.md
1. (bảng ghép)
claim as many jobs as there are free slots
-> Vòng lặp while let Some(job) = queue.next() kết hợp với slots.clone().acquire_owned().await trong hàm run_pool.
no slot free → wait until a job finishes
-> Cơ chế acquire_owned().await sẽ tự động block (chờ) nếu hết vé, hoặc tasks.join_next().await trong run_pool.
on shutdown: stop claiming
-> Nhánh biased; _ = token.cancelled() => { ... break; } trong tokio::select! của hàm run_pool.
wait for running jobs up to the grace period
-> Hàm tokio::time::timeout(grace, ...) mà bạn đã viết trong hàm serve (Day 12) hoặc concept chờ task trong run_pool.
cancel the rest and give them back
-> Việc đẩy job vào report.requeued / report.not_started và cơ chế handle.abort() trong hàm run_isolated / supervise.
Each job runs in its own task under tokio::time::timeout
-> Hàm run_isolated hoặc supervise mà bạn đã viết: let run = tokio::spawn(...) và tokio::time::timeout(limit, run).await.
a panic is caught
-> Nhánh Ok(Err(e)) if e.is_panic() trong hàm run_isolated và hàm panic_message mà bạn đã viết.
2.finished được rung ở đâu? Ở dòng cuối cùng của hàm supervise: finished.notify_one()
finished được chờ ở đâu? Trong vòng lặp chính, khi slots.available_permits() == 0
Trong pool.rs, ta dùng acquire_owned().await để chờ blocking cho đến khi có vé
3.Vì hàm store::claim được gọi với tham số free as i64 (số vé đang có). Database sẽ trả về tối đa đúng bằng số vé đó
4.Nếu quên nhánh shutdown.cancelled():
Ở sleep(poll_interval): Worker sẽ trễ thêm tối đa poll_interval
Ở sleep(delay) (nhánh lỗi): Worker sẽ trễ thêm tối đa MAX_ERROR_BACKOFF
5.Hàm reap (chạy định kỳ bởi các worker khác còn sống) sẽ quét các job có lease hết hạn và trả chúng về trạng thái pending để worker khác claim lại
6.nếu `supervise` không có `AbortOnDrop` task con vẫn tiếp tục chạy ngầm
7.Bạn gọi `handle.abort()` trong nhánh hết giờ. Framework không gọi `abort()` ở nhánh
đó. Task chạy job vẫn bị dừng khi hết giờ: nhờ let _abort = AbortOnDrop(run.abort_handle());
8.Nếu drop(permit) nằm trước record, ngay khi job chạy xong, slot được giải phóng. Vòng lặp chính sẽ lập tức claim job mới và spawn task mới
9.Tình huống dẫn đến "job finished after its lease was taken over":
Worker A claim Job X (lease 30s). Job X bị treo (hang) và chạy đến 40s vẫn chưa xong. Lúc 30s, lease hết hạn. Worker B chạy reap, thấy Job X hết hạn, cho rằng Worker A đã chết, nên B claim và chạy xong Job X. Lúc 40s, Worker A đột nhiên hết treo và hoàn thành, gọi record. Hàm mark_done trả về false vì Job X không còn thuộc quyền kiểm soát (locked_by) của Worker A nữa

## Hợp lý nhất / chưa hiểu
- Hợp lý nhất: Việc sử dụng AbortOnDrop (RAII pattern) để quản lý vòng đời của task con
- Chưa hiểu: tôi đang trong quá trình học tập, vẫn chưa hình dung được tất cả các luồng logic, hy vọng sẽ cải thiện từ từ theo thời gian.

## Tự phá test (phá **code**, ít nhất 1)
| Test | Đã phá chỗ nào trong code | Thông báo lỗi |
|---|---|---|
| | | |
