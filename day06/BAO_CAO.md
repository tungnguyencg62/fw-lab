# Ngày 6: báo cáo
Bắt đầu: hh:mm    Kết thúc: hh:mm

## Cách viết đề mới (khối VIỆC CẦN LÀM)
- Đã đủ rõ chưa? Chỗ nào vẫn phải xem test mới hiểu:
đã rõ
Rustlings xong error_handling và generics
## Bài 1 (orders.rs)
- `page(&orders, 0, 2)`: nếu không kiểm tra `page == 0` thì chuyện gì xảy ra:
thì trả slice rỗng `&[]`
## Bài 2 (retry.rs)
- Xóa chữ `move` trong `percent_off`: compiler báo gì:
Error: closure may outlive the current function, but it borrows `percent`, which is owned by the current function
may outlive borrowed value `percent`
retry.rs(59, 43): `percent` is borrowed here
retry.rs(59, 5): closure is returned here
retry.rs(59, 5): to force the closure to take ownership of `percent` (and any other referenced variables), use the `move` keyword: `move `
- Vì sao `retry` cần `FnMut` mà không phải `Fn`: vì FnMut sử dụng để sửa biến bên ngoài

## Bài 3 (shared.rs)
- Vì sao `Handler::handle` nhận `&self` mà vẫn sửa được bộ đếm:
nhờ mẫu interior mutability của RefCell<Stats> — quyền mượn để sửa được dời từ lúc biên dịch sang lúc chạy
- Test `reading_while_writing_panics_at_runtime` cho thấy điều gì mà compiler không bắt được:compiler không bắt được lỗi vi phạm luật mượn chồng chéo (vừa giữ tham chiếu đọc vừa mượn để sửa cùng lúc) khi dữ liệu được bọc trong RefCell

## Gợi ý đã dùng
-
