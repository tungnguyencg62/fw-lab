//! Sáu handler của API. BẠN VIẾT các thân hàm (chữ ký đã có sẵn).
//!
//! Một **handler** là một `async fn` mà axum gọi khi có request khớp route. Hai nửa của chữ ký:
//!
//! - **Tham số = extractor**: mỗi tham số cho axum biết "lấy thứ này từ request":
//!
//!   | Extractor        | Lấy gì                                                      | Khi sai                       |
//!   |------------------|-------------------------------------------------------------|-------------------------------|
//!   | `State(s)`       | `AppState` mà `.with_state(...)` đưa vào                    | (không sai được)              |
//!   | `Path(id)`       | tham số `{id}` trong đường dẫn, đổi sang kiểu bạn chọn (`u64`) | 400 (axum tự trả)          |
//!   | `Json(input)`    | body JSON, đổi sang struct (cần `Deserialize`)              | 400, 415 hoặc 422 (axum tự trả) |
//!
//!   Cú pháp `State(state): State<AppState>` là *destructuring* ở tham số: lấy thẳng giá trị bên trong.
//!   Extractor đọc **body** (`Json`) phải đứng **cuối** danh sách tham số (Ngày 21 giải thích vì sao).
//!
//! - **Kiểu trả về = `IntoResponse`**: bất cứ thứ gì axum đổi được thành HTTP response:
//!
//!   | Trả về                          | Response                                     |
//!   |---------------------------------|----------------------------------------------|
//!   | `StatusCode::NO_CONTENT`        | status đó, body rỗng                         |
//!   | `Json(giá_trị)`                 | 200, `content-type: application/json`        |
//!   | `(StatusCode::CREATED, Json(x))`| status đó kèm body JSON                      |
//!   | `Result<T, StatusCode>`         | `Ok(T)` → như `T`; `Err(code)` → response chỉ có status `code` |
//!
//! Hôm nay lỗi chỉ là status trống (`Err(StatusCode::NOT_FOUND)`). Ngày 17 thay bằng JSON lỗi thống nhất.
//!
//! THỨ TỰ LÀM (sau khi `lib.rs::router` xong): mỗi hàm một lần, chạy test của nó.
//!   1. `health`    → cargo test health
//!   2. `create`    → cargo test create
//!   3. `list`      → cargo test list
//!   4. `get_one`   → cargo test get_one
//!   5. `update`    → cargo test update
//!   6. `remove`    → cargo test remove
//!
//!   Cuối cùng: cargo test

use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use serde_json::{Value, json};

use crate::AppState;
use crate::models::{CreateNote, Note, UpdateNote};

/// MỤC ĐÍCH: `GET /health`: báo server còn sống. Load balancer và Docker gọi route này.
///
/// VIỆC CẦN LÀM: trả `Json(json!({"status": "ok"}))`.
///   (`json!` là macro của serde_json: viết JSON ngay trong code, ra `serde_json::Value`.)
///
/// TEST: `health_is_ok`
pub async fn health() -> Json<Value> {
    Json(json!({"status":"ok"}))
}

/// MỤC ĐÍCH: `POST /v1/notes`: tạo note.
///
/// VIỆC CẦN LÀM:
///   1. `let title = input.title.trim();` Nếu `title.is_empty()` → `return Err(StatusCode::BAD_REQUEST);`
///      (Tạm thời 400; Ngày 18 đổi thành 422 kèm danh sách trường sai.)
///   2. `let note = state.store.insert(title, &input.body);`
///   3. `Ok((StatusCode::CREATED, Json(note)))`
///
/// VÍ DỤ: body `{"title": "  Đi chợ  "}` → 201, `{"id": 1, "title": "Đi chợ", "body": ""}`
///
/// TEST: `create_returns_201_and_the_note`, `create_trims_the_title`, `create_rejects_a_blank_title`,
///       `create_without_a_body_uses_an_empty_one` (cần thêm `#[serde(default)]` ở `models.rs`)
pub async fn create(
    State(state): State<AppState>,
    Json(input): Json<CreateNote>,
) -> Result<(StatusCode, Json<Note>), StatusCode> {
    let title = input.title.trim();
    if title.is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }
    let note = state.store.insert(title, &input.body);
    Ok((StatusCode::CREATED, Json(note)))
}

/// MỤC ĐÍCH: `GET /v1/notes`: danh sách mọi note.
///
/// VIỆC CẦN LÀM: `Json(state.store.list())`. Một dòng.
///   (Ngày 28 sẽ thêm phân trang; hôm nay trả hết.)
///
/// TEST: `list_returns_notes_in_id_order`
pub async fn list(State(state): State<AppState>) -> Json<Vec<Note>> {
    Json(state.store.list())
}

/// MỤC ĐÍCH: `GET /v1/notes/{id}`: một note.
///
/// VIỆC CẦN LÀM: `state.store.get(id)` trả `Option<Note>`. Có → `Ok(Json(note))`; không → `Err(StatusCode::NOT_FOUND)`.
///   Gợi ý: `.map(Json).ok_or(StatusCode::NOT_FOUND)` (bạn đã dùng `ok_or` ở Ngày 4).
///
/// TEST: `get_one_returns_the_note`, `get_one_of_a_missing_note_is_404`, `a_path_that_is_not_a_number_is_400`
pub async fn get_one(
    State(state): State<AppState>,
    Path(id): Path<u64>,
) -> Result<Json<Note>, StatusCode> {
    state.store.get(id).map(Json).ok_or(StatusCode::NOT_FOUND)
}

/// MỤC ĐÍCH: `PATCH /v1/notes/{id}`: sửa một phần note.
///
/// VIỆC CẦN LÀM:
///   1. Có `title` mà sau `trim()` rỗng → `Err(StatusCode::BAD_REQUEST)`.
///      (Cùng luật với `create`. Trùng lặp này là cố ý, Ngày 18 gom lại.)
///   2. `state.store.update(id, title, body)`: `title` là `Option<&str>` đã `trim`; `body` là `Option<&str>`.
///      Gợi ý: `input.title.as_deref().map(str::trim)` đổi `Option<String>` thành `Option<&str>` đã bỏ khoảng trắng.
///   3. Có note → `Ok(Json(note))`; không → `Err(StatusCode::NOT_FOUND)`.
///
/// Thứ tự kiểm tra: **kiểm tra title trước** (400), rồi mới tìm note (404).
///
/// TEST: `update_changes_only_the_given_fields`, `update_of_a_missing_note_is_404`, `update_rejects_a_blank_title`
pub async fn update(
    State(state): State<AppState>,
    Path(id): Path<u64>,
    Json(input): Json<UpdateNote>,
) -> Result<Json<Note>, StatusCode> {
    let title = input.title.as_deref().map(str::trim);
    if title.is_some_and(str::is_empty) {
        return Err(StatusCode::BAD_REQUEST);
    }

    let body = input.body.as_deref();
    state
        .store
        .update(id, title, body)
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}

/// MỤC ĐÍCH: `DELETE /v1/notes/{id}`: xóa note.
///
/// VIỆC CẦN LÀM: `state.store.remove(id)` trả `bool`. Đã xóa → `StatusCode::NO_CONTENT` (204, body rỗng);
///   không có → `StatusCode::NOT_FOUND`. Kiểu trả về là `StatusCode` trần (nó cũng là `IntoResponse`).
///
/// TEST: `remove_returns_204_then_404`
pub async fn remove(State(state): State<AppState>, Path(id): Path<u64>) -> StatusCode {
    if state.store.remove(id) {
        StatusCode::NO_CONTENT
    } else {
        StatusCode::NOT_FOUND
    }
}
