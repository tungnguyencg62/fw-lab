//! Ngày 14: đọc `crates/jobs/src/worker.rs` của framework, rồi tự viết lại ba mảnh nhỏ của nó.
//!
//! Làm theo `fw-lab/day14/DOC_HIEU.md` (hướng dẫn đọc). Ba bài code dưới đây là ba hàm/kiểu
//! có thật trong file đó. **Viết trước khi nhìn bản của framework**; so sánh sau.
//!
//! Bài 1: backoff.rs        `error_backoff`: chờ lâu dần khi database lỗi liên tiếp
//! Bài 2: abort_on_drop.rs  `AbortOnDrop`: dừng task con khi task cha bị hủy (trait `Drop`)
//! Bài 3: panic_message.rs  lấy nội dung panic từ `JoinError` để ghi log

pub mod abort_on_drop;
pub mod backoff;
pub mod panic_message;
