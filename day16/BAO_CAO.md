# Ngày 16: báo cáo
Bắt đầu: hh:mm    Kết thúc: hh:mm

## Kết quả
Test qua: ___ / 19 (3 của store, 16 của API)

## Ba thí nghiệm (chép thông báo thật, rút gọn nếu dài)
- E1 (`/:id`): lỗi lúc nào, thông báo:
- E2 (`Json` đứng trước `State`): thông báo chính:
- E3 (bỏ `.with_state`): thông báo chính:

## Bảng gây lỗi bằng curl
| Lệnh | Đoán | Thực tế |
|---|---|---|
| `GET /v1/notes/abc` | | |
| JSON hỏng `{hỏng` | | |
| `{"title":5}` | | |
| thiếu `content-type` | | |
| `PUT /v1/notes` | | |
| `GET /v1/khong-co` | | |

Chỗ nào đoán sai, và vì sao:

## Câu hỏi
1. `Result<(StatusCode, Json<Note>), StatusCode>` dùng được làm kiểu trả về của handler vì sao?
2. `AppState` phải là `Clone`: vì sao, và `Clone` có tốn kém không (nhìn bên trong nó)?
3. Vì sao hai request cùng lúc không bao giờ nhận cùng một id? (Chỉ ra dòng trong `store.rs`.)
4. `PATCH` kiểm tra title **trước** khi tìm note. Nếu làm ngược lại, client nhận gì khi gửi title rỗng cho note không tồn tại? Có sao không?
5. Khởi động lại server thì danh sách rỗng. Vì sao? Ngày nào sửa việc này?

## Tự phá code (phá **code**, ít nhất 1)
| Đã phá chỗ nào trong code | Test nào thất bại | Thông báo lỗi |
|---|---|---|
| | | |

## Gợi ý đã dùng
-
