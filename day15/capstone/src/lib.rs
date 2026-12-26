//! Ngày 15: tự viết lại một worker hoàn chỉnh (bài ôn cuối Giai đoạn 2).
//!
//! Đề bài: `fw-lab/day15/DE_BAI.md`. Đọc đề trước khi mở các file dưới.
//!
//! Đã viết sẵn (chỉ đọc, KHÔNG sửa):
//!   - `queue.rs`   "database": bảng job trong bộ nhớ (claim, done, failed, reap, release)
//!   - `job.rs`     code của job giả (chạy xong, treo, panic) và `panic_message`
//!
//! BẠN VIẾT (mỗi file có `todo!()` hoặc thiếu một đoạn):
//!   - `guard.rs`      `AbortOnDrop`
//!   - `supervise.rs`  task trông một job: timeout, bắt panic, ghi kết quả
//!   - `worker.rs`     vòng lặp chính + tắt êm

pub mod guard;
pub mod job;
pub mod queue;
pub mod supervise;
pub mod worker;
