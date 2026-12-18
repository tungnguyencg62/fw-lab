//! Ngày 7: chạy song song bằng thread, dùng chung dữ liệu an toàn (`Arc`, `Mutex`),
//! và circuit breaker.
//!
//! Bài 1: threads.rs          thread, `Arc<Mutex<_>>`, `thread::scope`, channel
//! Bài 2: breaker.rs          circuit breaker: một máy trạng thái, chưa có thread
//! Bài 3: shared_breaker.rs   dùng breaker từ nhiều thread, không giữ khóa khi gọi ra ngoài
//!
//! Mỗi hàm cần viết có khối VIỆC CẦN LÀM ngay phía trên, như Ngày 6.

pub mod threads;

// Bỏ `//` ở từng dòng khi bắt đầu bài tương ứng.
pub mod breaker;
pub mod shared_breaker;
