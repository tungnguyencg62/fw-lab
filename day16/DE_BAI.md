# Ngày 16: API đầu tiên bằng axum

Từ hôm nay bạn xây **một app duy nhất**, `fw-lab/notes-api/`, và thêm một thứ vào nó mỗi ngày.
Thư mục `dayNN/` chỉ chứa đề và báo cáo; code luôn nằm trong `notes-api/`.

| Ngày | Thêm vào `notes-api` |
|---|---|
| **16** | **Năm route CRUD trên dữ liệu trong bộ nhớ** |
| 17 | Mọi lỗi trả cùng một dạng JSON `{"error": {...}}` |
| 18 | Validation: extractor `ValidatedJson` |
| 19 | Request id trong mọi dòng log |
| 20 | CORS, giới hạn body, timeout |
| 21–22 | Xác thực bằng token, IP của client |
| 24 | OpenAPI và Swagger UI |
| 25+ | Thay bộ nhớ bằng PostgreSQL, rồi Redis, RBAC, job, realtime |

Cuối Ngày 16 bạn có một server chạy thật: `curl` được, test được, tắt êm bằng Ctrl-C.

**Thời gian:** khoảng 3 giờ.

## Bước 0. Chuẩn bị (10 phút)

1. Đọc `fw-lab/HUONG_DAN_LAB.md` một lần (cách dùng lệnh `lab` và git).
2. Thêm vào `linkedProjects` trong `.vscode/settings.json`, rồi chạy **rust-analyzer: Restart server**:
   ```jsonc
   "fw-lab/notes-api/Cargo.toml",
   ```
3. Sửa nốt Ngày 15 (2 phút): xóa dòng comment cũ `// let claimed_jobs = ...` trong `worker.rs`, và bổ
   sung câu 6 (từ khóa **at-least-once**: hàng đợi hứa "ít nhất một lần", không hứa "đúng một lần").
   Commit lại phần này trước khi chạy `lab next` (lệnh đó đòi cây git sạch).

## Bước 1. Đọc (45 phút)

Axum tài liệu: https://docs.rs/axum/0.8.9/axum/. Đọc theo thứ tự:

1. Trang gốc: đoạn **Handlers**, **Extractors**, **Responses**, **Sharing state**.
2. Ví dụ `hello-world` và `todos` trong https://github.com/tokio-rs/axum/tree/main/examples.
   `todos` rất giống bài hôm nay, chỉ khác là nó dùng `Arc<RwLock<...>>` thay cho `Store`.

Hai điều cần nắm (bảng tóm tắt nằm đầu `src/handlers.rs`):

- Handler là một `async fn`. **Tham số là extractor** (lấy dữ liệu từ request), **kiểu trả về
  là `IntoResponse`** (thứ axum đổi được thành response).
- `Router::new().route(đường_dẫn, get(h1).post(h2))...with_state(state)`.

Đọc thêm file đã viết sẵn **`src/store.rs`** (10 phút): mỗi dòng dùng thứ bạn đã học ở Ngày 7 và 11.

## Bước 2. Làm bài

```sh
cd fw-lab/notes-api
cargo test            # lúc đầu: 16 test thất bại, 3 test của store qua
lab check             # kiểm tra đầy đủ: clippy, test hiển thị, test ẩn
```

Làm theo thứ tự này. Mỗi file có khối VIỆC CẦN LÀM trên từng hàm cần viết:

| # | File | Làm gì | Test |
|---|---|---|---|
| 1 | `src/models.rs` | Thêm **một** thuộc tính serde cho `CreateNote` | `create_without_a_body...` |
| 2 | `src/lib.rs` | `router`: ráp 3 đường dẫn, 6 handler, `with_state` | (làm xong cả 3 file rồi mới biên dịch qua test) |
| 3 | `src/handlers.rs` | 6 handler, từng hàm một | `health`, `create`, `list`, `get_one`, `update`, `remove` |
| 4 | `src/main.rs` | Mở cổng, `axum::serve`; tùy chọn: tắt êm bằng Ctrl-C | thử bằng `curl` |

Cú pháp đường dẫn của axum 0.8 là `/v1/notes/{id}`. Nhiều bài viết cũ dùng `/:id`; bản này **từ chối**
cú pháp cũ (xem thí nghiệm E1).

Test chạy mà không mở cổng mạng: `tests/api.rs` gọi thẳng `Router` như một hàm
(`app.clone().oneshot(request)`). Đọc nửa đầu file đó (30 dòng) để hiểu `call(...)`, vì từ giờ
mỗi ngày bạn sẽ thêm test theo cách này.

## Bước 3. Ba thí nghiệm lỗi quen thuộc của axum (20 phút)

Làm từng cái, ghi thông báo thật vào báo cáo, rồi **trả code về như cũ**.

| # | Sửa gì | Đoán trước | Khi nào lỗi |
|---|---|---|---|
| E1 | Trong `router`, đổi `"/v1/notes/{id}"` thành `"/v1/notes/:id"` | Biên dịch được không? Chạy thì sao? | Lúc chạy |
| E2 | Trong `create`, đổi thứ tự hai tham số: `Json(input)` đứng **trước** `State(state)` | Có biên dịch được không? | Lúc biên dịch |
| E3 | Trong `router`, xóa dòng `.with_state(state)` | Biên dịch được không? | Lúc biên dịch |

E1 hay gặp nhất khi làm theo bài hướng dẫn cũ. E2 cho bạn thấy lỗi axum khét tiếng nhất:
thông báo dài và không nói thẳng nguyên nhân. Axum có sẵn công cụ cho trường hợp này: thêm
`#[axum::debug_handler]` (cần feature `macros` của axum, bạn chưa bật nên chỉ cần biết nó tồn tại)
sẽ cho thông báo rõ hơn.

## Bước 4. Thử bằng curl (20 phút)

Terminal 1: `cargo run`. Terminal 2:

```sh
curl -i -X POST localhost:3000/v1/notes -H 'content-type: application/json' -d '{"title":"Đi chợ","body":"sữa"}'
curl -s localhost:3000/v1/notes | jq
curl -s localhost:3000/v1/notes/1 | jq
curl -s -X PATCH localhost:3000/v1/notes/1 -H 'content-type: application/json' -d '{"body":"sữa, trứng"}' | jq
curl -i -X DELETE localhost:3000/v1/notes/1
curl -i localhost:3000/v1/notes/1
```

Rồi gây lỗi có chủ đích. **Đoán status trước khi chạy**, điền vào bảng ở báo cáo:

| Lệnh | Đoán | Thực tế |
|---|---|---|
| `curl -i localhost:3000/v1/notes/abc` | | |
| `curl -i -X POST localhost:3000/v1/notes -H 'content-type: application/json' -d '{hỏng'` | | |
| `curl -i -X POST localhost:3000/v1/notes -H 'content-type: application/json' -d '{"title":5}'` | | |
| `curl -i -X POST localhost:3000/v1/notes -d '{"title":"x"}'` (không có `content-type`) | | |
| `curl -i -X PUT localhost:3000/v1/notes` | | |
| `curl -i localhost:3000/v1/khong-co` | | |

Nhìn **body** của các lỗi trên: toàn chữ thường, mỗi loại một kiểu, không có `request_id`. Ngày 17
sẽ sửa điều này.

Cuối cùng, nhấn Ctrl-C ở terminal 1 rồi `cargo run` lại, gọi `GET /v1/notes`: danh sách rỗng. Vì
sao? (Báo cáo, câu 5.)

## Bước 5. Báo cáo, so sánh, commit

1. Điền `fw-lab/day16/BAO_CAO.md`. Tự phá ít nhất **một** test bằng cách **phá code** (không sửa test),
   ví dụ: bỏ `.trim()` ở `create`, hoặc cho `remove` luôn trả 204.
2. `lab check` phải báo qua hết. Rồi:
   ```sh
   lab diff              # so sánh với bản chuẩn: bạn viết khác ở đâu?
   lab diff src/handlers.rs
   ```
3. Nếu bản chuẩn gọn hơn ở chỗ nào và bạn muốn lấy: `lab take src/handlers.rs`.
4. Chốt ngày:
   ```sh
   lab done              # fmt, kiểm tra lại, nhắc báo cáo còn trống, rồi commit
   git push
   ```
5. Muốn sang ngày sau: `lab next`.

**Nếu kẹt:** nhắn "gợi ý 1 `create`" (hoặc tên hàm khác) cho Claude như mọi ngày.
