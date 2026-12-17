//! Ngày 6: iterator, closure, con trỏ thông minh (`Box`, `Rc`, `RefCell`, `Cell`).
//!
//! Bài 1: orders.rs    báo cáo doanh thu từ danh sách đơn hàng, chỉ dùng iterator
//! Bài 2: retry.rs     hàm nhận closure và hàm trả về closure (Fn, FnMut, FnOnce)
//! Bài 3: shared.rs    nhiều chỗ cùng giữ và cùng sửa một dữ liệu (Rc, RefCell, Cell)
//!
//! Mỗi hàm cần viết có một khối "VIỆC CẦN LÀM" ngay phía trên: các bước, ví dụ,
//! và tên test kiểm tra hàm đó. Không cần đọc phần test để biết phải làm gì.

pub mod orders;

// Bỏ `//` ở từng dòng khi bắt đầu bài tương ứng.
pub mod retry;
pub mod shared;
