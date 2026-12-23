//! Ngày 12: channel, `select!`, worker tắt êm.
//!
//! Bài 1: channels.rs  channel có giới hạn; "actor": một task giữ dữ liệu, task khác gửi lệnh
//! Bài 2: select.rs    chờ nhiều thứ cùng lúc, lấy cái xong trước (`tokio::select!`)
//! Bài 3: worker.rs    worker chạy job; khi tắt: job đang chạy được làm xong (hoặc trả lại),
//!                     job chưa chạy không bị mất
//!
//! Cả ba module đã bật sẵn. Chạy test từng bài bằng lệnh trong `THỨ TỰ LÀM` của file đó.

pub mod channels;
pub mod select;
pub mod worker;
