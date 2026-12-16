//! Ngày 4: lỗi bằng `Result`, kiểu lỗi riêng (`thiserror`), toán tử `?`.
//!
//! Bài 1: parse.rs       đọc đơn hàng dạng chữ, mọi lỗi trả về bằng `Result`
//! Bài 2: file_store.rs  FileStore của Ngày 2, lần này báo lỗi I/O cho người gọi
//! Bài 3: app_error.rs   gom các loại lỗi thành một `AppError` có mã HTTP, như framework

pub mod parse;

// Bỏ `//` ở từng dòng khi bắt đầu bài tương ứng.
pub mod app_error;
pub mod file_store;
