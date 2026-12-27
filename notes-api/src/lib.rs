//! `notes-api`: API REST bạn xây dần từ Ngày 16 tới Ngày 51.
//!
//! Ngày 16: năm route CRUD trên dữ liệu trong bộ nhớ. Mỗi ngày sau thêm một thứ:
//! lỗi JSON thống nhất (17), validation (18), request id (19), CORS và timeout (20),
//! xác thực (21), IP client (22), OpenAPI (24), PostgreSQL (25), Redis (32)...
//!
//! Cấu trúc: `lib.rs` (router) → `handlers.rs` (xử lý request) → `store.rs` (dữ liệu).
//! `main.rs` chỉ khởi động server. Test nằm trong `tests/api.rs`, gọi thẳng `router()`.

pub mod handlers;
pub mod models;
pub mod store;

use std::sync::Arc;

use axum::{Router, routing::get};

use crate::store::Store;

/// Thứ mọi handler dùng chung. `Clone` rẻ: chỉ chép một `Arc` (Ngày 7).
/// Axum chép `AppState` cho mỗi request, nên nó **phải** là `Clone`.
#[derive(Clone, Default)]
pub struct AppState {
    pub store: Arc<Store>,
}

impl AppState {
    pub fn new() -> Self {
        Self::default()
    }
}

/// MỤC ĐÍCH: ráp các route thành một `Router`.
///
/// VIỆC CẦN LÀM: trả `Router::new()` rồi nối các `.route(...)` sau (dùng các hàm trong `handlers.rs`):
///
/// | Đường dẫn          | Phương thức                         | Handler                              |
/// |--------------------|-------------------------------------|--------------------------------------|
/// | `/health`          | GET                                 | `handlers::health`                   |
/// | `/v1/notes`        | GET, POST                           | `handlers::list`, `handlers::create` |
/// | `/v1/notes/{id}`   | GET, PATCH, DELETE                  | `get_one`, `update`, `remove`        |
///
/// Một đường dẫn có nhiều phương thức thì nối trong **một** `.route`:
///   `.route("/v1/notes", get(handlers::list).post(handlers::create))`
/// (`get`, `post`, `patch`, `delete` nằm trong `axum::routing`.)
///
/// `{id}` trong đường dẫn là tham số (axum 0.8; bản cũ viết `:id`). Handler lấy nó bằng `Path<u64>`.
///
/// Cuối cùng gọi `.with_state(state)`: đưa `AppState` cho mọi handler dùng `State<AppState>`.
///
/// TEST: mọi test trong `tests/api.rs`. Bắt đầu bằng `health_is_ok`.
pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/health", get(handlers::health))
        .route("/v1/notes", get(handlers::list).post(handlers::create))
        .route(
            "/v1/notes/{id}",
            get(handlers::get_one)
                .patch(handlers::update)
                .delete(handlers::remove),
        )
        .with_state(state)
}
