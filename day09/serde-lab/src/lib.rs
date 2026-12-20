//! Ngày 9: serde, đổi struct Rust thành JSON và ngược lại.
//!
//! Bài 1: error_body.rs  JSON lỗi của framework: `{"error":{"code","message","details","request_id"}}`
//! Bài 2: claims.rs      đọc claims trong token của GoTrue; trường thiếu, trường lạ, enum
//! Bài 3: device.rs      kiểm tra dữ liệu ngay lúc đọc JSON: kiểu `DeviceToken` không thể sai
//!
//! Mỗi bài có hai loại việc:
//!   - THÊM THUỘC TÍNH `#[serde(...)]` vào struct đã có sẵn (struct biên dịch được cả khi
//!     thiếu thuộc tính, nhưng test sẽ thất bại vì JSON ra hoặc vào không đúng).
//!   - VIẾT HÀM ở các chỗ `todo!()`, như mọi ngày.

pub mod error_body;

// Bỏ `//` ở từng dòng khi bắt đầu bài tương ứng.
pub mod claims;
pub mod device;
