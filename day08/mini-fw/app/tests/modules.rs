//! Test tích hợp (integration test): file trong thư mục `tests/` của một crate được biên dịch
//! như một crate **riêng**, chỉ dùng được những gì crate khác dùng được (phần `pub`).
//! Nó kiểm tra app như người dùng thật sẽ dùng: nhiều module cùng chạy.
//!
//! Chạy: cargo test -p app

use minifw::{App, Request, Response};

#[test]
fn notes_alone_works() {
    let app = App::new().module(notes::NotesModule);
    assert_eq!(app.check(), Ok(()));
    app.handle(&Request::post("/v1/notes", "sữa").as_user(1));
    assert_eq!(
        app.handle(&Request::get("/v1/notes").as_user(1)),
        Response::ok("sữa")
    );
}

// Bài 3: bỏ `/*` và `*/` quanh test dưới khi module `tasks` đã có.

#[test]
fn notes_and_tasks_live_side_by_side() {
    let app = App::new()
        .module(notes::NotesModule)
        .module(tasks::TasksModule);
    assert_eq!(app.check(), Ok(()));
    assert_eq!(app.module_names(), vec!["notes", "tasks"]);
    assert_eq!(
        app.permissions(),
        vec!["notes:create", "notes:read", "tasks:create", "tasks:read"]
    );

    app.handle(&Request::post("/v1/notes", "ghi chú").as_user(1));
    app.handle(&Request::post("/v1/tasks", "việc cần làm").as_user(1));
    // Hai module dùng chung một database nhưng khác bảng: không thấy dữ liệu của nhau.
    assert_eq!(
        app.handle(&Request::get("/v1/notes").as_user(1)),
        Response::ok("ghi chú")
    );
    assert_eq!(
        app.handle(&Request::get("/v1/tasks").as_user(1)),
        Response::ok("việc cần làm")
    );

    app.delete_user(1);
    assert_eq!(
        app.handle(&Request::get("/v1/tasks").as_user(1)),
        Response::ok("")
    );
}
