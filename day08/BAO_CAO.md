# Ngày 8: báo cáo
Bắt đầu: hh:mm    Kết thúc: hh:mm

Rustlings xong iterators.

## Bài 1 (minifw/src/app.rs)
- `check`: compiler đòi thêm derive nào cho `Method`, vì sao: Hash, để Method làm key trong HashSet

## Bài 2 (notes)
- Trong crate `app`, thử gọi thẳng `notes::handlers::list(...)`: compiler báo gì, vì sao:
trong main của app thì khi gõ notes:: thì không có gợi ý gì cả

## Bài 3 (tasks)
- Lần đầu cố ý giữ nguyên đường dẫn `/v1/notes` trong tasks: `cargo run -p app` in ra gì? DuplicateRoute { method: Get, path: "/v1/notes" }
- Liệt kê mọi chỗ bạn phải sửa để thêm một module (file nào, sửa gì):Trong `tasks/src/lib.rs`: `/v1/notes` → `/v1/tasks` (cả trong route và trong test).

## Đối chiếu với framework
Mở `rust-backend-framework/docs/module.md` mục 5 ("Thêm module mới"). Các bước ở đó giống Bài 3 ở đâu?
### Bước 1: tạo thư mục
cp -r modules/notes modules/tasks
### Bước 2: đổi tên trong module
### Bước 3: đăng ký với app
### Bước 4: chạy
cargo run

## Gợi ý đã dùng
-
