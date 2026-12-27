# Ngày 16: báo cáo
Bắt đầu: hh:mm    Kết thúc: hh:mm

## Kết quả
Test qua: ___ / 19 (3 của store, 16 của API)

## Ba thí nghiệm (chép thông báo thật, rút gọn nếu dài)
- E1 (`/:id`): lỗi lúc nào, thông báo: biên dịch được, Path segments must not start with `:`. For capture groups, use `{capture}`. If you meant to literally match a segment starting with a colon, call `without_v07_checks` on the router
- E2 (`Json` đứng trước `State`): thông báo chính:Không biên dịch được,Error: the trait bound `fn(Json<CreateNote>, State<AppState>) -> _ {create}: Handler<_, _>` is not satisfied
- E3 (bỏ `.with_state`): thông báo chính:Error: mismatched types
expected struct `Router<()>`
   found struct `Router<AppState>`
lib.rs(52, 35): expected `Router` because of return type

## Bảng gây lỗi bằng curl
| Lệnh | Đoán | Thực tế |
|---|---|---|
| `GET /v1/notes/abc` |not_found |BAD_REQUEST |
| JSON hỏng `{hỏng` | Bad Request|Bad Request |
| `{"title":5}` | StatusCode::CREATED|Unprocessable | 
| thiếu `content-type` |BAD_REQUEST | Unsupported|
| `PUT /v1/notes` | BAD_REQUEST| Method Not Allowed|
| `GET /v1/khong-co` | not_found|  Not Found|

Chỗ nào đoán sai, và vì sao:{"title":5} do tôi nghĩ là dữ liệu gửi lên đều là String

## Câu hỏi
1. `Result<(StatusCode, Json<Note>), StatusCode>` dùng được làm kiểu trả về của handler vì sao?
Vì tất cả các thành phần trong kiểu dữ liệu này đều implement trait IntoResponse của Axum
2. `AppState` phải là `Clone`: vì sao, và `Clone` có tốn kém không (nhìn bên trong nó)?
Axum xử lý nhiều request cùng lúc (concurrently) trên các thread/task khác nhau. Để truyền AppState vào mỗi handler mà không "di chuyển" (move) ownership của nó
3. Vì sao hai request cùng lúc không bao giờ nhận cùng một id? (Chỉ ra dòng trong `store.rs`.)
last_id: AtomicU64,
4. `PATCH` kiểm tra title **trước** khi tìm note. Nếu làm ngược lại, client nhận gì khi gửi title rỗng cho note không tồn tại? Có sao không?
Từ chối dữ liệu rác (invalid payload) ngay lập tức mà không cần tốn tài nguyên để truy vấn Database
Nó che giấu việc resource có tồn tại hay không. Dữ liệu không hợp lệ thì luôn bị từ chối (400 Bad Request), bất kể ID đó có thật hay không
5. Khởi động lại server thì danh sách rỗng. Vì sao? Ngày nào sửa việc này?
Hiện tại, Store của bạn đang lưu trữ dữ liệu hoàn toàn trong RAM (bộ nhớ tạm) thông qua BTreeMap

## Tự phá code (phá **code**, ít nhất 1)
| Đã phá chỗ nào trong code | Test nào thất bại | Thông báo lỗi |
|---|---|---|
| | | |
handlers.rs update bỏ kiểm tra
if title.is_some_and(str::is_empty) {
        return Err(StatusCode::BAD_REQUEST);
    }
update_rejects_a_blank_title
## Gợi ý đã dùng
-
