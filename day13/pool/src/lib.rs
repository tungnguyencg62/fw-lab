//! Ngày 13: một job hỏng không được làm hỏng cả worker.
//!
//! Bài 1: isolate.rs  chạy một job trong task riêng, có giới hạn thời gian; job treo bị dừng
//!                    thật sự, job panic không làm sập worker
//! Bài 2: pool.rs     chạy nhiều job cùng lúc nhưng có giới hạn (Semaphore), dừng nhận job
//!                    mới khi có lệnh tắt (CancellationToken)
//! Bài 3: đọc code tắt server của framework (không viết code; câu hỏi trong BAO_CAO.md)
//!
//! `job.rs` đã viết sẵn: kiểu `Job` và hàm `run_job` giả lập một job.

pub mod isolate;
pub mod job;
pub mod pool;
