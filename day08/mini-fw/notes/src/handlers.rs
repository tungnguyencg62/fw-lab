//! Handler của module notes. BẠN VIẾT các chỗ `todo!()`.
//!
//! `pub(crate) fn`: `lib.rs` (cùng crate) dùng được để khai báo route; crate khác không
//! gọi thẳng được handler. Muốn dùng, phải đi qua `App::handle`, như request thật.

use minifw::{Ctx, Request, Response};

use crate::TABLE;

/// MỤC ĐÍCH: `GET /v1/notes`: nội dung mọi note của user đang đăng nhập, mỗi note một dòng.
///
/// VIỆC CẦN LÀM:
///   1. Lấy user: `let Some(user) = req.user_id else { return Response::unauthorized(); };`
///      (cú pháp `let ... else` bạn đã dùng ở Ngày 5).
///   2. Khóa database: `let db = ctx.db.lock().unwrap();`
///   3. Lấy các dòng: `db.list(TABLE, user)`; lấy `text` của từng dòng.
///   4. Nối các `text` bằng `"\n"` và trả `Response::ok(chuỗi_đã_nối)`.
///      Không có note nào → `Response::ok("")`.
///
/// VÍ DỤ: user 1 có "sữa", "trứng" → 200, body "sữa\ntrứng"
///
/// TEST: `create_then_list`, `users_see_only_their_own_notes`, `anonymous_requests_get_401`
/// GỢI Ý API: `.iter().map(|row| row.text.as_str()).collect::<Vec<_>>().join("\n")`
pub(crate) fn list(ctx: &Ctx, req: &Request) -> Response {
    let Some(user) = req.user_id else {
        return Response::unauthorized();
    };
    let db = ctx.db.lock().unwrap();
    let rows = db.list(TABLE, user);
    Response::ok(
        rows.iter()
            .map(|row| row.text.as_str())
            .collect::<Vec<_>>()
            .join("\n"),
    )
}

/// MỤC ĐÍCH: `POST /v1/notes`: tạo note mới, nội dung là `req.body`.
///
/// VIỆC CẦN LÀM:
///   1. Lấy user như `list`; không có → `Response::unauthorized()`.
///   2. `let text = req.body.trim();`
///      Rỗng → `Response::bad_request("text must not be empty")` (đúng chuỗi này, test so sánh).
///   3. Khóa database, `let id = db.insert(TABLE, user, text);`
///   4. Trả `Response::created(id.to_string())`.
///
/// TEST: `create_then_list`, `an_empty_note_is_a_400`, `anonymous_requests_get_401`
pub(crate) fn create(ctx: &Ctx, req: &Request) -> Response {
    let Some(user) = req.user_id else {
        return Response::unauthorized();
    };
    let text = req.body.trim();
    if text.is_empty() {
        return Response::bad_request("text must not be empty");
    }
    let id = ctx.db.lock().unwrap().insert(TABLE, user, text);
    Response::created(id.to_string())
}
