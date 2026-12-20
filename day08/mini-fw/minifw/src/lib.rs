//! `minifw`: một framework thu nhỏ, cùng ý tưởng với crate `fw` của rust-backend-framework.
//!
//! - `http.rs`   Request, Response (đã viết sẵn)
//! - `db.rs`     một "database" trong bộ nhớ (đã viết sẵn)
//! - `module.rs` trait `Module`, `Route`, `Ctx` (đã viết sẵn): hợp đồng giữa framework và module
//! - `app.rs`    `App`: gom các module, kiểm tra lúc khởi động, chuyển request tới đúng handler (BẠN VIẾT)
//!
//! VỀ `mod` VÀ `pub use`:
//! - `mod app;` nghĩa là "file app.rs là một phần của crate này". Không có `mod` thì
//!   file không được biên dịch (bài học Ngày 2 với cache.rs).
//! - `mod` không có `pub`: crate khác **không** thấy `minifw::app::...`.
//! - `pub use app::App;`: crate khác viết được `minifw::App`. Đây là "mặt tiền" của crate:
//!   chọn đúng những gì cho người dùng thấy, giấu phần còn lại. Framework làm y như vậy
//!   trong `rust-backend-framework/crates/fw/src/lib.rs`.

mod app;
mod db;
mod http;
mod module;

pub use app::{App, StartupError};
pub use db::{Db, Row};
pub use http::{Method, Request, Response};
pub use module::{Ctx, Handler, Module, Route};
