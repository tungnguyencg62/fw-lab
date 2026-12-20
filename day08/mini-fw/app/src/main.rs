//! Chương trình chạy: đăng ký module và gửi thử vài request.
//! Giống `template/app/src/main.rs`: app chỉ liệt kê module, mọi thứ khác do framework lo.
//!
//! Chạy (sau khi xong Bài 1 và 2): cargo run -p app

use minifw::{App, Request};

fn main() {
    let app = App::new()
        .module(notes::NotesModule)
        .module(tasks::TasksModule);

    // Bài 3: thêm `.module(tasks::TasksModule)` vào dòng trên.

    if let Err(e) = app.check() {
        eprintln!("cấu hình sai: {e:?}");
        std::process::exit(1);
    }
    println!("modules: {:?}", app.module_names());
    println!("permissions: {:?}", app.permissions());

    let requests = [
        Request::post("/v1/notes", "đi chợ").as_user(1),
        Request::post("/v1/notes", "   ").as_user(1),
        Request::get("/v1/notes").as_user(1),
        Request::get("/v1/notes"),
        Request::get("/v1/khong-co"),
    ];
    for req in &requests {
        let res = app.handle(req);
        println!(
            "{:?} {} (user {:?}) → {} {:?}",
            req.method, req.path, req.user_id, res.status, res.body
        );
    }
}
