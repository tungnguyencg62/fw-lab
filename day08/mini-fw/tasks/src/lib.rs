//! Bài 2. Module `tasks`: một crate riêng, chỉ phụ thuộc `minifw`.
//! Giống `template/modules/tasks` của framework, rút gọn còn 2 file.
//!
//! - `lib.rs`      cài trait `Module`: tên, route, permission, xóa dữ liệu (BẠN VIẾT `impl Module`)
//! - `handlers.rs` hai handler `list` và `create` (BẠN VIẾT)
//!
//! THỨ TỰ LÀM (trong thư mục day08/mini-fw):
//!   1. `handlers.rs`: `list`, `create`
//!   2. `impl Module for TasksModule` ở cuối file này
//!   3. cargo test -p tasks
//!
//! Cần làm xong Bài 1 (`minifw/src/app.rs`) trước, vì test ở đây dùng `App`.

mod handlers;

use minifw::{Ctx, Method, Module, Route};

/// Tên bảng của module. Một hằng số, dùng ở cả `handlers.rs` và `erase_user`,
/// để không gõ sai chữ "notes" ở hai nơi.
/// `pub(crate)`: mọi file trong crate `notes` thấy được, crate khác thì không.
pub(crate) const TABLE: &str = "tasks";

/// Module notes. Struct không có field: mọi dữ liệu nằm trong database của `Ctx`.
pub struct TasksModule;

// MỤC ĐÍCH: cài trait `Module` cho `TasksModule`.
//
// VIỆC CẦN LÀM: bỏ `/*` và `*/` quanh khối bên dưới, rồi thay mỗi `todo!()`:
//   - `name`:        trả "tasks".
//   - `routes`:      trả 2 route:
//                      GET  "/v1/notes" → handlers::list
//                      POST "/v1/notes" → handlers::create
//                    Mỗi route là `Route { method: Method::Get, path: "/v1/notes", handler: handlers::list }`.
//   - `permissions`: trả ["tasks:read", "tasks:create"].
//   - `erase_user`:  khóa database rồi xóa mọi dòng của user trong bảng TABLE:
//                    `ctx.db.lock().unwrap().delete_owner(TABLE, user_id);`
//
// TEST: mọi test trong file này.
//
// (Khối đang nằm trong `/* */` để crate biên dịch được trước khi bạn bắt đầu.)

impl Module for TasksModule {
    fn name(&self) -> &'static str {
        "tasks"
    }

    fn routes(&self) -> Vec<Route> {
        vec![
            Route {
                method: Method::Get,
                path: "/v1/tasks",
                handler: handlers::list,
            },
            Route {
                method: Method::Post,
                path: "/v1/tasks",
                handler: handlers::create,
            },
        ]
    }

    fn permissions(&self) -> Vec<&'static str> {
        vec!["tasks:read", "tasks:create"]
    }

    fn erase_user(&self, ctx: &Ctx, user_id: u64) {
        ctx.db.lock().unwrap().delete_owner(TABLE, user_id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use minifw::{App, Request, Response};

    fn app() -> App {
        App::new().module(TasksModule)
    }

    #[test]
    fn the_module_passes_the_startup_check() {
        let app = app();
        assert_eq!(app.check(), Ok(()));
        assert_eq!(app.module_names(), vec!["tasks"]);
        assert_eq!(app.permissions(), vec!["tasks:create", "tasks:read"]);
    }

    #[test]
    fn create_then_list() {
        let app = app();
        let res = app.handle(&Request::post("/v1/tasks", "  sữa  ").as_user(1));
        assert_eq!(res.status, 201);
        app.handle(&Request::post("/v1/tasks", "trứng").as_user(1));
        assert_eq!(
            app.handle(&Request::get("/v1/tasks").as_user(1)),
            Response::ok("sữa\ntrứng")
        );
    }

    #[test]
    fn users_see_only_their_own_notes() {
        let app = app();
        app.handle(&Request::post("/v1/tasks", "của An").as_user(1));
        app.handle(&Request::post("/v1/tasks", "của Bình").as_user(2));
        assert_eq!(
            app.handle(&Request::get("/v1/tasks").as_user(2)),
            Response::ok("của Bình")
        );
        assert_eq!(
            app.handle(&Request::get("/v1/tasks").as_user(3)),
            Response::ok("")
        );
    }

    #[test]
    fn anonymous_requests_get_401() {
        let app = app();
        assert_eq!(app.handle(&Request::get("/v1/tasks")).status, 401);
        assert_eq!(app.handle(&Request::post("/v1/tasks", "x")).status, 401);
    }

    #[test]
    fn an_empty_note_is_a_400() {
        let app = app();
        let res = app.handle(&Request::post("/v1/tasks", "   ").as_user(1));
        assert_eq!(res, Response::bad_request("text must not be empty"));
    }

    #[test]
    fn deleting_a_user_erases_their_notes() {
        let app = app();
        app.handle(&Request::post("/v1/tasks", "của An").as_user(1));
        app.handle(&Request::post("/v1/tasks", "của Bình").as_user(2));
        app.delete_user(1);
        assert_eq!(
            app.handle(&Request::get("/v1/tasks").as_user(1)),
            Response::ok("")
        );
        assert_eq!(
            app.handle(&Request::get("/v1/tasks").as_user(2)),
            Response::ok("của Bình")
        );
    }
}
