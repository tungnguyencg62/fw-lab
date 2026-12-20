//! Hợp đồng giữa framework và module. ĐÃ VIẾT SẴN, chỉ đọc (nhưng đọc kỹ: đây là trọng tâm của ngày).
//!
//! Framework viết trước, module viết sau, và framework **không biết** module nào sẽ có.
//! Trait `Module` là lời hứa: "module nào cài trait này thì framework chạy được nó".
//! So với `rust-backend-framework/crates/fw/src/module.rs`: cùng ý tưởng, ít method hơn.

use std::sync::{Arc, Mutex};

use crate::db::Db;
use crate::http::{Method, Request, Response};

/// Những thứ framework đưa cho mọi handler: ở đây chỉ có database.
/// Framework thật có thêm Redis, auth, job, realtime...
///
/// `Arc<Mutex<Db>>` (Ngày 7): mọi handler dùng chung một database. `Clone` chỉ chép `Arc`.
#[derive(Debug, Clone, Default)]
pub struct Ctx {
    pub db: Arc<Mutex<Db>>,
}

/// Một handler: một hàm nhận `Ctx` và `Request`, trả `Response`.
///
/// `fn(...) -> ...` (chữ `fn` thường) là **con trỏ hàm**: trỏ tới một hàm có tên, hoặc một
/// closure **không mang theo biến nào**. Đủ cho bài này và đơn giản hơn `Box<dyn Fn>`.
pub type Handler = fn(&Ctx, &Request) -> Response;

/// Một route: phương thức + đường dẫn → handler.
#[derive(Debug, Clone, Copy)]
pub struct Route {
    pub method: Method,
    pub path: &'static str,
    pub handler: Handler,
}

/// Một module nghiệp vụ.
///
/// `Send + Sync`: module có thể được dùng từ nhiều thread (server thật), như framework thật.
pub trait Module: Send + Sync {
    /// Tên, không trùng giữa các module. Ví dụ `"notes"`.
    fn name(&self) -> &'static str;

    /// Các route của module.
    fn routes(&self) -> Vec<Route>;

    /// Các permission module khai báo, ví dụ `"notes:create"`.
    /// Method **mặc định** (Ngày 5): module không cần permission thì không phải viết.
    fn permissions(&self) -> Vec<&'static str> {
        Vec::new()
    }

    /// Gọi khi user xóa tài khoản: module xóa dữ liệu của user đó.
    /// Mặc định không làm gì. Framework thật: `user_data_erasers` (Phase 8).
    fn erase_user(&self, _ctx: &Ctx, _user_id: u64) {}
}
