# Bài 3. Thêm module `tasks`

MỤC ĐÍCH: thêm một module thứ hai bằng cách chép `notes`, đúng như khi thêm module vào một
dự án tạo từ template (`rust-backend-framework/docs/module.md` mục 5).

Làm từng bước, chạy lệnh kiểm tra của bước đó rồi mới sang bước sau.
Mọi lệnh chạy trong thư mục `day08/mini-fw`.

## Bước 1. Chép crate

```sh
cp -r notes tasks
```

## Bước 2. Đổi tên trong `tasks/`

| File | Đổi |
|---|---|
| `tasks/Cargo.toml` | `name = "notes"` → `name = "tasks"` |
| `tasks/src/lib.rs` | `NotesModule` → `TasksModule` (mọi chỗ, kể cả trong test) |
| `tasks/src/lib.rs` | `TABLE` = `"tasks"`; `name()` trả `"tasks"` |
| `tasks/src/lib.rs` | permission `"notes:read"`, `"notes:create"` → `"tasks:read"`, `"tasks:create"` (cả trong test `the_module_passes_the_startup_check`) |
| `tasks/src/lib.rs` | **Chưa đổi** đường dẫn `/v1/notes`. Giữ nguyên để bước 4 thấy `check` bắt lỗi |
| `tasks/src/lib.rs` | doc comment đầu file: sửa cho đúng module mới |

Trong VS Code có thể dùng `Ctrl+H` (tìm và thay) chỉ trong file đang mở.

## Bước 3. Đăng ký ở 3 chỗ

1. `Cargo.toml` gốc của workspace:
   - `members = ["minifw", "notes", "tasks", "app"]`
   - thêm dòng `tasks = { path = "tasks" }` dưới `[workspace.dependencies]`
2. `app/Cargo.toml`: thay dòng chú thích bằng `tasks.workspace = true`
3. `app/src/main.rs`: `App::new().module(notes::NotesModule).module(tasks::TasksModule)`

Kiểm tra: `cargo build` (phải biên dịch được).

## Bước 4. Để `check` bắt lỗi

```sh
cargo run -p app
```

Đường dẫn của `tasks` vẫn là `/v1/notes`, nên phải thấy:

```
cấu hình sai: DuplicateRoute { method: Get, path: "/v1/notes" }
```

Nếu không có `check`, app vẫn chạy, nhưng mọi request `/v1/notes` chỉ tới module đầu tiên;
module `tasks` không bao giờ được gọi, và không ai biết. Ghi kết quả vào báo cáo.

## Bước 5. Sửa đường dẫn

Trong `tasks/src/lib.rs`: `/v1/notes` → `/v1/tasks` (cả trong route và trong test).

Kiểm tra: `cargo run -p app` in `modules: ["notes", "tasks"]`.

## Bước 6. Test tích hợp

Trong `app/tests/modules.rs`, bỏ `/*` và `*/` quanh test `notes_and_tasks_live_side_by_side`.

Kiểm tra cuối cùng:

```sh
cargo clippy --all-targets -- -D warnings
cargo test
```

`cargo test` ở gốc workspace chạy test của **mọi** crate: minifw (8), notes (6), tasks (6), app (2).
