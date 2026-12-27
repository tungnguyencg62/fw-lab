//! Kiểu dữ liệu của API: một note, và hai loại body mà client gửi lên.
//!
//! Ba struct, ba vai trò (framework cũng tách như vậy, xem `template/modules/notes/src/http.rs`):
//!   - `Note`        thứ API trả về (chỉ cần `Serialize`: Rust → JSON)
//!   - `CreateNote`  body của `POST /v1/notes` (chỉ cần `Deserialize`: JSON → Rust)
//!   - `UpdateNote`  body của `PATCH /v1/notes/{id}` (`Deserialize`; mọi trường tùy chọn)
//!
//! Ngày 9 (serde): bạn đã làm việc này. Hôm nay chỉ có MỘT thuộc tính cần thêm, ở `CreateNote`.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Note {
    pub id: u64,
    pub title: String,
    pub body: String,
}

// VIỆC CẦN LÀM: client được phép bỏ qua `body` khi tạo note (`{"title": "Đi chợ"}`).
//   Hiện tại thiếu `body` thì serde báo `missing field`, và axum trả lỗi 422.
//   Thêm `#[serde(default)]` ngay trên dòng `pub body: String,` (giá trị mặc định của
//   `String` là chuỗi rỗng).
//
//   TEST: `create_without_a_body_uses_an_empty_one`
#[derive(Debug, Deserialize)]
pub struct CreateNote {
    pub title: String,
    #[serde(default)]
    pub body: String,
}

/// Mọi trường là `Option`: client chỉ gửi những gì muốn đổi. Trường thiếu → `None` (serde tự làm).
#[derive(Debug, Deserialize)]
pub struct UpdateNote {
    pub title: Option<String>,
    pub body: Option<String>,
}
