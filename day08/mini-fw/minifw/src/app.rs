//! Bài 1. `App`: gom các module lại và chạy chúng. BẠN VIẾT các chỗ `todo!()`.
//!
//! Dự án dùng framework viết như sau (giống `app/src/main.rs` của template):
//!
//! ```text
//! let app = App::new()
//!     .module(notes::NotesModule)
//!     .module(tasks::TasksModule);
//! app.check()?;                 // lỗi cấu hình thì dừng ngay lúc khởi động
//! let res = app.handle(&request);
//! ```
//!
//! THỨ TỰ LÀM (chạy trong thư mục day08/mini-fw):
//!   1. `new`, `module`, `module_names`: cargo test -p minifw names
//!   2. `handle`: cargo test -p minifw dispatch
//!   3. `permissions`: cargo test -p minifw permissions
//!   4. `check`: cargo test -p minifw check
//!   5. `delete_user`: cargo test -p minifw delete_user
//!
//!   Cuối cùng: cargo test -p minifw
//!
//! `-p minifw`: chỉ chạy test của crate `minifw` trong workspace.

use std::collections::HashSet;

use crate::http::{Method, Request, Response};
use crate::module::{Ctx, Module};

/// Lỗi phát hiện lúc khởi động (trong `check`).
#[derive(Debug, PartialEq, Eq)]
pub enum StartupError {
    /// Hai module cùng tên.
    DuplicateModule(&'static str),
    /// Hai route (của cùng hoặc khác module) cùng phương thức và đường dẫn.
    DuplicateRoute { method: Method, path: &'static str },
}

pub struct App {
    /// Các module, khác kiểu nhau, nên phải là `dyn Module` (Ngày 5).
    modules: Vec<Box<dyn Module>>,
    ctx: Ctx,
}

impl App {
    /// MỤC ĐÍCH: một app chưa có module nào.
    ///
    /// VIỆC CẦN LÀM: trả `Self { modules: Vec::new(), ctx: Ctx::default() }`.
    ///
    /// TEST: `module_names_keep_registration_order`
    pub fn new() -> Self {
        Self {
            modules: Vec::new(),
            ctx: Ctx::default(),
        }
    }

    /// MỤC ĐÍCH: thêm một module. Trả lại `self` để viết nối tiếp `.module(a).module(b)`
    /// (gọi là "builder", framework dùng đúng kiểu này).
    ///
    /// VIỆC CẦN LÀM:
    ///   1. Bọc `m` vào `Box::new(m)` và đẩy vào `self.modules`.
    ///   2. Trả `self`.
    ///
    /// VỀ `impl Module + 'static`: nhận **bất kỳ** kiểu nào cài `Module`. `'static` nghĩa là
    ///   module không mượn dữ liệu tạm nào, nên giữ được trong app suốt đời chương trình.
    ///   Tham số là `mut self` (lấy luôn app cũ, sửa, trả lại), không phải `&mut self`.
    ///
    /// TEST: `module_names_keep_registration_order`
    pub fn module(mut self, m: impl Module + 'static) -> Self {
        self.modules.push(Box::new(m));
        self
    }

    /// MỤC ĐÍCH: tên các module, theo thứ tự đăng ký.
    ///
    /// VIỆC CẦN LÀM: đi qua `self.modules`, lấy `.name()` của từng cái, gom thành `Vec`.
    ///
    /// TEST: `module_names_keep_registration_order`
    pub fn module_names(&self) -> Vec<&'static str> {
        self.modules.iter().map(|m| m.name()).collect()
    }

    /// MỤC ĐÍCH: `Ctx` của app, để test và module đọc database.
    /// ĐÃ VIẾT SẴN.
    pub fn ctx(&self) -> &Ctx {
        &self.ctx
    }

    /// MỤC ĐÍCH: chuyển một request tới đúng handler.
    ///
    /// VIỆC CẦN LÀM:
    ///   1. Đi qua mọi module, mọi route của module (`m.routes()`).
    ///   2. Tìm route có `route.method == req.method` **và** `route.path == req.path`.
    ///   3. Tìm thấy: gọi `(route.handler)(&self.ctx, req)` và trả kết quả.
    ///      (Dấu ngoặc quanh `route.handler`: gọi hàm đang nằm trong một field.)
    ///   4. Không thấy: `Response::not_found()`.
    ///
    /// VÍ DỤ: module `ping` có route `GET /ping` trả "pong":
    ///   `GET /ping` → 200 "pong";  `POST /ping` → 404;  `GET /khac` → 404
    ///
    /// TEST: `routes_are_dispatched_by_method_and_path`, `an_empty_app_answers_404`
    /// GỢI Ý API: `.iter().flat_map(|m| m.routes())` cho ra mọi route của mọi module
    ///   thành một dãy; rồi `.find(|r| ...)`; rồi `match` hoặc `.map(...).unwrap_or_else(...)`.
    pub fn handle(&self, req: &Request) -> Response {
        self.modules
            .iter()
            .flat_map(|m| m.routes())
            .find(|r| r.method == req.method && r.path == req.path)
            .map_or_else(Response::not_found, |r| (r.handler)(&self.ctx, req))
    }

    /// MỤC ĐÍCH: mọi permission của mọi module, sắp xếp tăng dần, không trùng.
    ///
    /// VIỆC CẦN LÀM:
    ///   1. Gom `permissions()` của mọi module vào một `Vec`.
    ///   2. `.sort()` rồi `.dedup()` (dedup chỉ xóa phần tử trùng **đứng cạnh nhau**,
    ///      nên phải sort trước).
    ///
    /// VÍ DỤ: module A có ["b:read", "a:read"], module B có ["a:read"] → ["a:read", "b:read"]
    ///
    /// TEST: `permissions_are_merged_sorted_and_unique`
    pub fn permissions(&self) -> Vec<&'static str> {
        let mut permissions = self
            .modules
            .iter()
            .flat_map(|m| m.permissions())
            .collect::<Vec<_>>();

        permissions.sort();

        permissions.dedup();

        permissions
    }

    /// MỤC ĐÍCH: kiểm tra cấu hình lúc khởi động. Lỗi thì dừng chương trình **ngay**,
    /// thay vì chạy và trả sai cho người dùng sau này.
    ///
    /// VIỆC CẦN LÀM:
    ///   1. Tên module: đi qua `self.modules`, giữ một `HashSet` các tên đã gặp.
    ///      Gặp tên đã có → `return Err(StartupError::DuplicateModule(tên));`
    ///   2. Route: tương tự, `HashSet` các cặp `(route.method, route.path)`.
    ///      Gặp cặp đã có → `return Err(StartupError::DuplicateRoute { method, path });`
    ///   3. Không có gì trùng → `Ok(())`.
    ///
    /// VỀ `HashSet`: `use std::collections::HashSet;`. `set.insert(x)` trả `false` khi `x`
    ///   **đã có**: dùng luôn kết quả đó để biết có trùng không.
    ///   `Method` dùng làm khóa được vì có `#[derive(PartialEq, Eq)]`... và còn thiếu một
    ///   derive nữa: compiler sẽ báo derive nào. Thêm nó vào `Method` trong `http.rs`.
    ///
    /// VÌ SAO QUAN TRỌNG: hai module cùng khai báo `GET /v1/notes`, `handle` chỉ chạy cái
    ///   đầu tiên, cái sau bị lờ đi **im lặng**. Framework thật cũng dừng lúc khởi động
    ///   khi migration của hai module trùng version (`docs/module.md`).
    ///
    /// TEST: `check_accepts_a_good_app`, `check_rejects_duplicate_module_names`,
    ///       `check_rejects_duplicate_routes`
    pub fn check(&self) -> Result<(), StartupError> {
        let mut module_names: HashSet<&'static str> = HashSet::new();
        let mut routes: HashSet<(Method, &'static str)> = HashSet::new();

        for m in &self.modules {
            if !module_names.insert(m.name()) {
                return Err(StartupError::DuplicateModule(m.name()));
            }

            for route in m.routes() {
                if !routes.insert((route.method, route.path)) {
                    return Err(StartupError::DuplicateRoute {
                        method: route.method,
                        path: route.path,
                    });
                }
            }
        }
        Ok(())
    }

    /// MỤC ĐÍCH: user xóa tài khoản: mọi module xóa dữ liệu của user đó.
    ///
    /// VIỆC CẦN LÀM: với mỗi module, gọi `m.erase_user(&self.ctx, user_id)`.
    ///
    /// TEST: `delete_user_asks_every_module`
    pub fn delete_user(&self, user_id: u64) {
        self.modules
            .iter()
            .for_each(|m| m.erase_user(&self.ctx, user_id));
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::module::Route;

    /// Module dùng cho test: một route `GET /ping`.
    struct Ping;

    impl Module for Ping {
        fn name(&self) -> &'static str {
            "ping"
        }
        fn routes(&self) -> Vec<Route> {
            vec![Route {
                method: Method::Get,
                path: "/ping",
                handler: |_ctx, _req| Response::ok("pong"),
            }]
        }
        fn permissions(&self) -> Vec<&'static str> {
            vec!["ping:read", "shared:read"]
        }
    }

    /// Module dùng cho test: lưu dữ liệu trong bảng "memo" và xóa khi user bị xóa.
    struct Memo;

    impl Module for Memo {
        fn name(&self) -> &'static str {
            "memo"
        }
        fn routes(&self) -> Vec<Route> {
            vec![Route {
                method: Method::Post,
                path: "/ping", // cùng đường dẫn với Ping nhưng khác phương thức: không trùng
                handler: |_ctx, _req| Response::created("memo"),
            }]
        }
        fn permissions(&self) -> Vec<&'static str> {
            vec!["shared:read", "memo:write"]
        }
        fn erase_user(&self, ctx: &Ctx, user_id: u64) {
            ctx.db.lock().unwrap().delete_owner("memo", user_id);
        }
    }

    /// Module dùng cho test: trùng tên và trùng route với Ping.
    struct PingCopy;

    impl Module for PingCopy {
        fn name(&self) -> &'static str {
            "ping-copy"
        }
        fn routes(&self) -> Vec<Route> {
            Ping.routes()
        }
    }

    #[test]
    fn module_names_keep_registration_order() {
        let app = App::new().module(Memo).module(Ping);
        assert_eq!(app.module_names(), vec!["memo", "ping"]);
        assert!(App::new().module_names().is_empty());
    }

    #[test]
    fn routes_are_dispatched_by_method_and_path() {
        let app = App::new().module(Ping).module(Memo);
        assert_eq!(app.handle(&Request::get("/ping")), Response::ok("pong"));
        assert_eq!(
            app.handle(&Request::post("/ping", "")),
            Response::created("memo")
        );
        assert_eq!(app.handle(&Request::delete("/ping")).status, 404);
        assert_eq!(app.handle(&Request::get("/khac")).status, 404);
    }

    #[test]
    fn an_empty_app_answers_404() {
        assert_eq!(App::new().handle(&Request::get("/")), Response::not_found());
    }

    #[test]
    fn permissions_are_merged_sorted_and_unique() {
        let app = App::new().module(Ping).module(Memo);
        assert_eq!(
            app.permissions(),
            vec!["memo:write", "ping:read", "shared:read"]
        );
    }

    #[test]
    fn check_accepts_a_good_app() {
        assert_eq!(App::new().module(Ping).module(Memo).check(), Ok(()));
        assert_eq!(App::new().check(), Ok(()));
    }

    #[test]
    fn check_rejects_duplicate_module_names() {
        let app = App::new().module(Ping).module(Memo).module(Ping);
        assert_eq!(app.check(), Err(StartupError::DuplicateModule("ping")));
    }

    #[test]
    fn check_rejects_duplicate_routes() {
        let app = App::new().module(Ping).module(PingCopy);
        assert_eq!(
            app.check(),
            Err(StartupError::DuplicateRoute {
                method: Method::Get,
                path: "/ping"
            })
        );
    }

    #[test]
    fn delete_user_asks_every_module() {
        let app = App::new().module(Ping).module(Memo);
        {
            let mut db = app.ctx().db.lock().unwrap();
            db.insert("memo", 1, "của user 1");
            db.insert("memo", 2, "của user 2");
        } // mở khóa trước khi gọi delete_user (bài học Ngày 7)
        app.delete_user(1);
        let db = app.ctx().db.lock().unwrap();
        assert!(db.list("memo", 1).is_empty());
        assert_eq!(db.list("memo", 2).len(), 1);
    }
}
