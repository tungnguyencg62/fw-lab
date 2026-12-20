# Ngày 9: báo cáo
Bắt đầu: hh:mm    Kết thúc: hh:mm

Rustlings làm xong smart_pointers.

## Bài 1 (error_body.rs)
- Trước khi thêm `skip_serializing_if`, JSON của `not_found(None)` trông thế nào?
test báo lỗi
assertion `left == right` failed
  left: "{\"error\":{\"code\":\"not_found\",\"message\":\"resource not found\",\"details\":[],\"request_id\":\"abc-123\"}}"
 right: "{\"error\":{\"code\":\"not_found\",\"message\":\"resource not found\",\"request_id\":\"abc-123\"}}"

 assertion `left == right` failed
  left: "{\"error\":{\"code\":\"not_found\",\"message\":\"resource not found\",\"request_id\":null}}"
 right: "{\"error\":{\"code\":\"not_found\",\"message\":\"resource not found\"}}"
 
## Bài 2 (claims.rs)
- Vì sao không được dùng `user_metadata` để quyết định user có quyền admin hay không?
user_metadata là dữ liệu người dùng gửi lên, không an toàn 
## Bài 3 (device.rs)
- Chạy test trước khi thêm `try_from = "String"`: test nào thất bại, vì sao?
invalid_tokens_are_rejected_while_parsing, vì pub struct DeviceToken(String); không tự động gọi TryFrom<String> — nó deserialize thẳng String rồi bọc vào DeviceToken(value)
- "Parse, don't validate" nghĩa là gì (bằng lời của bạn)? chuyển dữ liệu thô thành một kiểu dữ liệu mới (như DeviceToken) chỉ có thể tồn tại khi dữ liệu đã hợp lệ

## Gợi ý đã dùng
-
