//! Bài 2. Claims trong access token của GoTrue.
//!
//! Access token là một JWT: ba phần nối bằng dấu chấm. Phần giữa là JSON gọi là "claims":
//! token này của ai, hết hạn lúc nào... Bài này bỏ qua phần chữ ký (Ngày 37), chỉ đọc JSON.
//! Một payload thật của GoTrue có dạng như `REAL_PAYLOAD` trong phần test: có nhiều trường
//! mà app không dùng (`aud`, `amr`, `app_metadata`...).
//!
//! Ba điều serde làm sẵn mà bạn cần biết:
//!   1. **Trường lạ bị bỏ qua.** JSON có `aud`, struct không có `aud`: không lỗi.
//!      GoTrue thêm trường mới ở phiên bản sau thì app cũ vẫn chạy.
//!   2. **Trường kiểu `Option<T>` bị thiếu → `None`**, không cần thêm gì.
//!   3. **Trường kiểu khác bị thiếu → lỗi** `missing field`, trừ khi có `#[serde(default)]`.
//!
//! Framework: `rust-backend-framework/crates/auth/src/claims.rs`.
//!
//! THỨ TỰ LÀM:
//!   1. Thêm thuộc tính cho `Role` và `Claims` (khối VIỆC CẦN LÀM 1 và 2)
//!   2. `parse_claims`: cargo test parse
//!   3. `display_name`: cargo test display_name
//!
//!   Cuối cùng: cargo test claims

use serde::Deserialize;

// VIỆC CẦN LÀM 1: GoTrue ghi role bằng chữ thường có gạch dưới: "authenticated", "anon",
//   "service_role". Mặc định serde đọc đúng tên biến thể của Rust ("Authenticated", "Anon",
//   "ServiceRole"), nên "authenticated" sẽ lỗi.
//
//   Ngay trên `pub enum Role` (dưới dòng `#[derive(...)]`) thêm:
//       #[serde(rename_all = "snake_case")]
//
//   TEST: `parses_a_real_gotrue_payload`, `parses_every_role`

/// Role của GoTrue. **Không phải** role phân quyền của app (`admin`, `member`: Ngày 40).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Authenticated,
    Anon,
    ServiceRole,
}

// VIỆC CẦN LÀM 2: token của user ẩn danh không có `user_metadata` và `is_anonymous`.
//   Hai trường này không phải `Option`, nên thiếu sẽ báo lỗi `missing field`.
//
//   Ngay trên `pub user_metadata: serde_json::Value,` thêm `#[serde(default)]`
//   (giá trị mặc định của `Value` là `Value::Null`).
//   Ngay trên `pub is_anonymous: bool,` thêm `#[serde(default)]` (mặc định `false`).
//   `email` là `Option`, không cần thêm.
//
//   TEST: `missing_optional_claims_get_defaults`

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Claims {
    /// Id của user.
    pub sub: String,
    pub session_id: String,
    pub role: Role,
    pub email: Option<String>,
    /// Dữ liệu tự do. **User tự sửa được**: không bao giờ dùng để phân quyền.
    #[serde(default)]
    pub user_metadata: serde_json::Value,
    #[serde(default)]
    pub is_anonymous: bool,
    /// Hết hạn lúc nào: số giây kể từ 1/1/1970 (Unix time).
    pub exp: i64,
}

#[derive(Debug, thiserror::Error)]
pub enum ClaimsError {
    #[error("claims are not valid: {0}")]
    Json(#[from] serde_json::Error),
    #[error("token expired")]
    Expired,
}

/// MỤC ĐÍCH: đọc claims từ JSON và từ chối token đã hết hạn.
///
/// VIỆC CẦN LÀM:
///   1. `let claims: Claims = serde_json::from_str(json)?;`
///      (`?` đổi `serde_json::Error` thành `ClaimsError::Json` nhờ `#[from]`, như Ngày 4.)
///   2. Nếu `claims.exp <= now` thì `Err(ClaimsError::Expired)`.
///      (`now` truyền vào, không tự đọc đồng hồ: bài học Ngày 5.)
///   3. Ngược lại `Ok(claims)`.
///
/// TEST: `parses_a_real_gotrue_payload`, `an_expired_token_is_rejected`,
///       `an_unknown_role_is_an_error`, `a_wrong_type_is_an_error`
pub fn parse_claims(json: &str, now: i64) -> Result<Claims, ClaimsError> {
    let claims: Claims = serde_json::from_str(json)?;
    if claims.exp <= now {
        Err(ClaimsError::Expired)
    } else {
        Ok(claims)
    }
}

/// MỤC ĐÍCH: tên hiển thị của user, để chào "Xin chào ...".
///
/// VIỆC CẦN LÀM: thử lần lượt, cái nào có thì dùng:
///   1. `user_metadata["full_name"]` nếu là **chuỗi**, và sau khi `trim()` không rỗng.
///   2. `email` nếu có.
///   3. `"người dùng"`.
///
/// VỀ `serde_json::Value`: JSON chưa biết trước hình dạng. `value["full_name"]` lấy trường
///   (không có thì trả `Value::Null`, **không panic**). `.as_str()` trả `Option<&str>`:
///   `Some` nếu đúng là chuỗi, `None` nếu là số, null, object...
///
/// VÍ DỤ:
///   - metadata `{"full_name": " An "}` → `"An"`
///   - metadata `{"full_name": 42}`, email `"an@example.com"` → `"an@example.com"`
///   - không metadata, không email → `"người dùng"`
///
/// TEST: `display_name_prefers_the_full_name`, `display_name_falls_back`
/// GỢI Ý API: `.as_str().map(str::trim).filter(|s| !s.is_empty())`, rồi `.or(...)`,
///   `.unwrap_or("người dùng")`, `.to_string()`.
pub fn display_name(claims: &Claims) -> String {
    let full_name = claims
        .user_metadata
        .get("full_name")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    if let Some(f_name) = full_name {
        return f_name;
    }
    if let Some(email) = claims.email.clone() {
        email
    } else {
        "người dùng".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: i64 = 1_800_000_000;

    /// Payload thật của GoTrue (giá trị đã đổi).
    const REAL_PAYLOAD: &str = r#"{
        "iss": "http://127.0.0.1:9999",
        "sub": "7b1c2f1e-1111-4a5b-9c9d-1234567890ab",
        "aud": "authenticated",
        "exp": 1800000300,
        "iat": 1800000000,
        "email": "an@example.com",
        "phone": "",
        "app_metadata": {"provider": "email", "providers": ["email"]},
        "user_metadata": {"email_verified": true, "full_name": "Nguyễn An"},
        "role": "authenticated",
        "aal": "aal1",
        "amr": [{"method": "otp", "timestamp": 1800000000}],
        "session_id": "0f0e0d0c-2222-4b4b-8c8c-abcdefabcdef",
        "is_anonymous": false
    }"#;

    #[test]
    fn parses_a_real_gotrue_payload() {
        let c = parse_claims(REAL_PAYLOAD, NOW).expect("payload hợp lệ");
        assert_eq!(c.sub, "7b1c2f1e-1111-4a5b-9c9d-1234567890ab");
        assert_eq!(c.role, Role::Authenticated);
        assert_eq!(c.email.as_deref(), Some("an@example.com"));
        assert!(!c.is_anonymous);
        assert_eq!(c.exp, 1_800_000_300);
    }

    #[test]
    fn parses_every_role() {
        for (json, role) in [
            ("authenticated", Role::Authenticated),
            ("anon", Role::Anon),
            ("service_role", Role::ServiceRole),
        ] {
            let payload = format!(
                r#"{{"sub":"u","session_id":"s","role":"{json}","exp":{}}}"#,
                NOW + 1
            );
            assert_eq!(parse_claims(&payload, NOW).unwrap().role, role, "{json}");
        }
    }

    #[test]
    fn missing_optional_claims_get_defaults() {
        let payload = r#"{"sub":"u","session_id":"s","role":"anon","exp":1800000100}"#;
        let c = parse_claims(payload, NOW)
            .expect("thiếu email, user_metadata, is_anonymous vẫn hợp lệ");
        assert_eq!(c.email, None);
        assert_eq!(c.user_metadata, serde_json::Value::Null);
        assert!(!c.is_anonymous);
    }

    #[test]
    fn an_expired_token_is_rejected() {
        let payload = r#"{"sub":"u","session_id":"s","role":"anon","exp":1800000000}"#;
        assert!(matches!(
            parse_claims(payload, NOW),
            Err(ClaimsError::Expired)
        ));
    }

    #[test]
    fn an_unknown_role_is_an_error() {
        let payload = r#"{"sub":"u","session_id":"s","role":"admin","exp":1800000100}"#;
        let err = parse_claims(payload, NOW).unwrap_err();
        assert!(err.to_string().contains("unknown variant `admin`"), "{err}");
    }

    #[test]
    fn a_wrong_type_is_an_error() {
        let payload = r#"{"sub":"u","session_id":"s","role":"anon","exp":"ngày mai"}"#;
        let err = parse_claims(payload, NOW).unwrap_err();
        assert!(err.to_string().contains("invalid type"), "{err}");
    }

    fn claims_with(metadata: serde_json::Value, email: Option<&str>) -> Claims {
        Claims {
            sub: "u".into(),
            session_id: "s".into(),
            role: Role::Authenticated,
            email: email.map(String::from),
            user_metadata: metadata,
            is_anonymous: false,
            exp: NOW + 1,
        }
    }

    #[test]
    fn display_name_prefers_the_full_name() {
        let c = parse_claims(REAL_PAYLOAD, NOW).unwrap();
        assert_eq!(display_name(&c), "Nguyễn An");
        let c = claims_with(
            serde_json::json!({"full_name": "  An  "}),
            Some("an@example.com"),
        );
        assert_eq!(display_name(&c), "An");
    }

    #[test]
    fn display_name_falls_back() {
        let c = claims_with(serde_json::json!({"full_name": 42}), Some("an@example.com"));
        assert_eq!(display_name(&c), "an@example.com");
        let c = claims_with(
            serde_json::json!({"full_name": "   "}),
            Some("an@example.com"),
        );
        assert_eq!(display_name(&c), "an@example.com");
        let c = claims_with(serde_json::Value::Null, None);
        assert_eq!(display_name(&c), "người dùng");
    }
}
