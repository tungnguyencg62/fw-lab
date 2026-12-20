//! Bài 1. JSON lỗi của API.
//!
//! Mọi lỗi của app trả cùng một dạng (`template/docs/built-in.md` mục 13):
//!
//! ```json
//! {"error":{"code":"validation_failed","message":"request validation failed",
//!           "details":[{"field":"title","message":"must not be empty"}],
//!           "request_id":"abc-123"}}
//! ```
//!
//! `details` chỉ có khi là lỗi validation; `request_id` chỉ có khi request có id.
//! Khi không có, hai trường này **không xuất hiện** trong JSON (không phải `[]` hay `null`),
//! để JSON gọn và frontend chỉ cần kiểm tra "có trường này không".
//! Framework: `rust-backend-framework/crates/kernel/src/error.rs`, struct `ErrorDetail`.
//!
//! THỨ TỰ LÀM:
//!   1. Thêm thuộc tính cho `ErrorDetail` (khối VIỆC CẦN LÀM 1 ngay dưới)
//!   2. `not_found`, `to_json`: cargo test not_found
//!   3. `validation_failed`: cargo test validation
//!   4. `parse`: cargo test parse
//!
//!   Cuối cùng: cargo test error_body

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FieldError {
    pub field: String,
    pub message: String,
}

// VIỆC CẦN LÀM 1: thêm thuộc tính cho hai trường cuối của `ErrorDetail`.
//
//   Ngay trên `pub details: Vec<FieldError>,` thêm:
//       #[serde(default, skip_serializing_if = "Vec::is_empty")]
//   Ngay trên `pub request_id: Option<String>,` thêm:
//       #[serde(default, skip_serializing_if = "Option::is_none")]
//
//   Nghĩa:
//   - `skip_serializing_if = "Vec::is_empty"`: khi **ghi** JSON, bỏ trường nếu hàm
//     `Vec::is_empty(&details)` trả true. Tương tự `Option::is_none` cho request_id.
//   - `default`: khi **đọc** JSON, trường bị thiếu thì dùng giá trị mặc định
//     (`Vec::new()`, `None`) thay vì báo lỗi "missing field". Cần cái này vì JSON do
//     chính chúng ta ghi ra có thể thiếu hai trường đó.
//
//   TEST: `not_found_has_no_details_and_no_request_id`, `parse_fills_missing_optional_fields`

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ErrorDetail {
    pub code: String,
    pub message: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub details: Vec<FieldError>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ErrorBody {
    pub error: ErrorDetail,
}

/// MỤC ĐÍCH: lỗi 404.
///
/// VIỆC CẦN LÀM: trả `ErrorBody` với
///   - `code`: `"not_found"`
///   - `message`: `"resource not found"`
///   - `details`: rỗng
///   - `request_id`: `request_id` đổi từ `Option<&str>` sang `Option<String>`
///     (GỢI Ý: `request_id.map(String::from)` hoặc `.map(|s| s.to_string())`)
///
/// TEST: `not_found_has_no_details_and_no_request_id`, `not_found_with_a_request_id`
pub fn not_found(request_id: Option<&str>) -> ErrorBody {
    ErrorBody {
        error: ErrorDetail {
            code: "not_found".to_string(),
            message: "resource not found".to_string(),
            details: vec![],
            request_id: request_id.map(str::to_owned),
        },
    }
}

/// MỤC ĐÍCH: lỗi 422 kèm danh sách trường sai.
///
/// VIỆC CẦN LÀM: trả `ErrorBody` với
///   - `code`: `"validation_failed"`, `message`: `"request validation failed"`
///   - `details`: mỗi cặp `(field, message)` trong `fields` thành một `FieldError`, giữ thứ tự
///   - `request_id`: như `not_found`
///
/// VÍ DỤ: `validation_failed(&[("title", "must not be empty")], None)`
///   → JSON `{"error":{"code":"validation_failed","message":"request validation failed",
///            "details":[{"field":"title","message":"must not be empty"}]}}`
///
/// TEST: `validation_failed_lists_the_fields`
/// GỢI Ý API: `fields.iter().map(|(f, m)| FieldError { ... }).collect()`
pub fn validation_failed(fields: &[(&str, &str)], request_id: Option<&str>) -> ErrorBody {
    ErrorBody {
        error: ErrorDetail {
            code: "validation_failed".to_string(),
            message: "request validation failed".to_string(),
            details: fields
                .iter()
                .map(|(f, m)| FieldError {
                    field: f.to_string(),
                    message: m.to_string(),
                })
                .collect(),
            request_id: request_id.map(str::to_owned),
        },
    }
}

/// MỤC ĐÍCH: ghi `ErrorBody` thành chuỗi JSON (một dòng, không khoảng trắng thừa).
///
/// VIỆC CẦN LÀM: `serde_json::to_string(body).expect("...")`.
///
/// VỀ `expect`: `to_string` trả `Result`, nhưng với struct chỉ gồm `String`, `Vec`, `Option`
///   thì không bao giờ lỗi. Đây là trường hợp hiếm được phép dùng `expect`: viết rõ lý do
///   trong thông báo, ví dụ `.expect("ErrorBody always serializes")`.
///
/// TEST: mọi test có so sánh chuỗi JSON.
pub fn to_json(body: &ErrorBody) -> String {
    serde_json::to_string(body).expect("ErrorBody always serializes")
}

/// MỤC ĐÍCH: đọc JSON lỗi (ví dụ: test e2e đọc response của app).
///
/// VIỆC CẦN LÀM: `serde_json::from_str(json)`. Một dòng: kiểu trả về đã đúng.
///
/// TEST: `parse_fills_missing_optional_fields`, `parse_reports_what_is_wrong`
pub fn parse(json: &str) -> Result<ErrorBody, serde_json::Error> {
    serde_json::from_str(json)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn not_found_has_no_details_and_no_request_id() {
        assert_eq!(
            to_json(&not_found(None)),
            r#"{"error":{"code":"not_found","message":"resource not found"}}"#
        );
    }

    #[test]
    fn not_found_with_a_request_id() {
        assert_eq!(
            to_json(&not_found(Some("abc-123"))),
            r#"{"error":{"code":"not_found","message":"resource not found","request_id":"abc-123"}}"#
        );
    }

    #[test]
    fn validation_failed_lists_the_fields() {
        let body = validation_failed(
            &[("title", "must not be empty"), ("body", "too long")],
            None,
        );
        assert_eq!(
            to_json(&body),
            concat!(
                r#"{"error":{"code":"validation_failed","message":"request validation failed","#,
                r#""details":[{"field":"title","message":"must not be empty"},"#,
                r#"{"field":"body","message":"too long"}]}}"#
            )
        );
    }

    #[test]
    fn parse_fills_missing_optional_fields() {
        let body = parse(r#"{"error":{"code":"not_found","message":"resource not found"}}"#)
            .expect("valid JSON");
        assert_eq!(body, not_found(None));
        // Đọc lại đúng thứ mình đã ghi ra.
        let original = validation_failed(&[("title", "x")], Some("r1"));
        assert_eq!(parse(&to_json(&original)).unwrap(), original);
    }

    #[test]
    fn parse_reports_what_is_wrong() {
        let err = parse(r#"{"error":{"message":"no code"}}"#).unwrap_err();
        assert!(err.to_string().contains("missing field `code`"), "{err}");

        let err = parse("{\"error\": ").unwrap_err();
        assert!(err.is_eof(), "JSON bị cắt giữa chừng: {err}");
    }
}
