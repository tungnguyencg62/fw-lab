//! Ngày 11: async và tokio.
//!
//! Bài 1: basics.rs   `async fn`, `.await`, chạy tuần tự hay đồng thời, timeout
//! Bài 2: shared.rs   nhiều task dùng chung dữ liệu; khi nào dùng Mutex của std, khi nào của tokio
//! Bài 3: echo.rs     server TCP đầu tiên của bạn: mỗi kết nối một task
//!
//! Cả ba module đã bật sẵn. Chạy test của từng bài bằng lệnh trong `THỨ TỰ LÀM` của file đó
//! (`cargo test` không kèm tên sẽ chạy cả những bài chưa làm, và chúng thất bại).

pub mod basics;
pub mod echo;
pub mod shared;
