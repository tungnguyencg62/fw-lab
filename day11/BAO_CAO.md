# Ngày 11: báo cáo
Bắt đầu: hh:mm    Kết thúc: hh:mm

## Sửa Ngày 10
- Đã đổi test của store sang `tempfile` chưa: chưa
- Vì sao `path.exists()` trước khi đọc file có thể làm mất dữ liệu:
tạm thời bỏ qua, tôi sẽ tìm hiểu sau.
## Bài 1 (basics.rs)
- Vì sao `total_concurrent` chỉ mất 100 ms còn `total_sequential` mất 300 ms:
total_sequential phải chạy tuần tự

## Bài 2 (shared.rs)
- Thông báo lỗi chính của test `holding_a_std_guard_across_await` (bỏ `//`):
Error: future cannot be sent between threads safely
within `{async block@src/shared.rs:121:22: 121:32}`, the trait `Send` is not implemented for `std::sync::MutexGuard<'_, HashMap<String, u64>>`
shared.rs(123, 40): future is not `Send` as this value is used across an await
spawn.rs(176, 21): required by a bound in `tokio::spawn`

## Bài 3 (echo.rs)
- Thử bỏ `tokio::spawn` trong `serve` (gọi `handle_connection(...).await?` thẳng): chuyện gì xảy ra với test `many_clients...`?
- Đã thử bằng `nc` chưa:

## Tự phá test (bắt buộc, ít nhất 1)
| Test | Đã phá chỗ nào | Thông báo lỗi |
|---|---|---|
| | | |
one_client_gets_its_lines_back_in_upper_case, từ Some("XIN CHÀO") thành Some("xin chào")
assertion `left == right` failed
  left: Some("XIN CHÀO")
 right: Some("xin chào")
## Gợi ý đã dùng
-
