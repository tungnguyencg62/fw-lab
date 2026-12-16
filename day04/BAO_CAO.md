# Ngày 4: báo cáo
Bắt đầu: hh:mm    Kết thúc: hh:mm

## Sửa Ngày 3
- Test Bài 4 sau khi sửa: tạm sửa sai `take` (chỉ trả item, không xóa khỏi giỏ) thì test có thất bại không? Thông báo lỗi là gì? take_removes_the_item FAILED left: Some(Item { name: "sữa", qty: 2 })
 right: None
- `shout`: đã đổi sang cách nào, vì sao `leak()` không dùng được trong server: shout trả về  String (title.to_uppercase())

Rustlings (30 phút) đã hoàn thành structs, enums, strings.

## Bài 1 (parse.rs)
- Chỗ khó nhất: parse_qty
- `?` làm gì ở `parse_line` (bằng lời của bạn): lấy số lượng (qty) hoặc là trả lỗi

## Bài 2 (file_store.rs)
- Vì sao `open()` phải xử lý riêng lỗi `NotFound`: vì với một kho lưu trữ mới, "file chưa tồn tại" là trạng thái khởi đầu bình thường chứ không phải lỗi
- Nếu chương trình bị tắt đúng lúc `save()` đang ghi dở thì file ra sao? 
file có thể bị rỗng hoàn toàn hoặc bị cắt cụt giữa chừng một dòng JSON(Chỉ cần suy nghĩ, chưa cần sửa.)

## Bài 3 (app_error.rs)
- Vì sao lỗi 500 không trả chi tiết cho người dùng:Tránh lộ thông tin nhạy cảm,người dùng không thể tự khắc phục

## Gợi ý đã dùng
-
