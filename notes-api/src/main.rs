//! Khởi động server. Giống `template/app/src/main.rs` ở chỗ: file này mỏng,
//! mọi thứ khác nằm trong thư viện (`lib.rs`) để test gọi được mà không cần mở cổng.

// MỤC ĐÍCH: mở cổng 3000 và phục vụ API cho tới khi nhấn Ctrl-C.
//
// VIỆC CẦN LÀM (thay `todo!()` trong `main`):
//   1. Tạo state và router:
//        let app = notes_api::router(notes_api::AppState::new());
//   2. Mở cổng, như echo server của Ngày 11:
//        let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.expect("...");
//      (Cổng 3000 bận thì lỗi `Address already in use`: tắt chương trình đang giữ nó.)
//   3. In địa chỉ: println!("listening on http://{}", listener.local_addr().unwrap());
//   4. Phục vụ: `axum::serve(listener, app).await.expect("server error");`
//
// Thử bằng tay sau khi xong `lib.rs` và `handlers.rs`: xem `fw-lab/day16/DE_BAI.md`, mục "Thử bằng curl".
//
// BÀI THÊM (không bắt buộc): tắt êm khi nhấn Ctrl-C. `axum::serve(...)` có method
//   `.with_graceful_shutdown(future)`; `future` hoàn thành khi `tokio::signal::ctrl_c().await` trả về.

#[tokio::main]
async fn main() {
    let app = notes_api::router(notes_api::AppState::new());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .expect("cannot bind 127.0.0.1:3000 (is the port in use?)");

    println!("listening on http://{}", listener.local_addr().unwrap());
    axum::serve(listener, app)
        .with_graceful_shutdown(async { tokio::signal::ctrl_c().await.expect("listen for Ctrl-C") })
        .await
        .expect("server error");
}
