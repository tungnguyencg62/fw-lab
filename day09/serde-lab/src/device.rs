//! Bài 3. Kiểm tra dữ liệu ngay lúc đọc JSON.
//!
//! App mobile đăng ký nhận push bằng body:
//! ```json
//! {"token": "fcm-token-rất-dài...", "platform": "android", "locale": "vi"}
//! ```
//! (Framework: `PUT /v1/push/devices/{token}` của `crates/push`, Phase 9.)
//!
//! Cách thường thấy: đọc `token` thành `String`, rồi nhớ kiểm tra ở chỗ dùng. Quên một chỗ
//! là có lỗi. Cách tốt hơn, và là cách framework làm với `Channel` của realtime: tạo kiểu
//! `DeviceToken` mà **chỉ tạo được khi hợp lệ**. Serde gọi bước kiểm tra lúc đọc JSON, nên
//! body sai bị từ chối ngay ở cửa vào (422), và mọi code phía sau nhận `DeviceToken`
//! không cần kiểm tra lại. Người ta gọi cách này là "parse, don't validate".
//!
//! THỨ TỰ LÀM:
//!   1. Thêm thuộc tính cho `Platform` (VIỆC CẦN LÀM 1)
//!   2. `TryFrom<String> for DeviceToken`, `From<DeviceToken> for String`, `as_str`
//!   3. Thêm thuộc tính cho `DeviceToken` (VIỆC CẦN LÀM 2)
//!   4. cargo test device

use serde::{Deserialize, Serialize};

/// Token dài nhất chấp nhận, tính bằng byte.
pub const MAX_TOKEN_BYTES: usize = 4096;

// VIỆC CẦN LÀM 1: app mobile gửi "android", "ios" (chữ thường).
//   Ngay trên `pub enum Platform` (dưới `#[derive(...)]`) thêm:
//       #[serde(rename_all = "lowercase")]
//   (Framework: `crates/push/src/store.rs`, enum `Platform`, dòng giống hệt.)
//
//   TEST: `parses_a_valid_registration`, `an_unknown_platform_is_rejected`

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Platform {
    Android,
    Ios,
}

// VIỆC CẦN LÀM 2 (làm SAU khi viết xong hai `impl` bên dưới):
//   Ngay trên `pub struct DeviceToken(String);` (dưới `#[derive(...)]`) thêm:
//       #[serde(try_from = "String", into = "String")]
//
//   Nghĩa:
//   - `try_from = "String"`: khi **đọc**, serde đọc một `String` rồi gọi
//     `DeviceToken::try_from(chuỗi)`. `Err(thông báo)` thì cả lần đọc JSON lỗi, kèm thông báo đó.
//   - `into = "String"`: khi **ghi**, serde đổi `DeviceToken` thành `String` (dùng `From`)
//     rồi ghi chuỗi đó: `"abc"`. Với struct chỉ có một trường như `DeviceToken`, serde vốn
//     đã ghi thẳng chuỗi bên trong; `into` thật sự cần khi struct có nhiều trường nhưng JSON
//     chỉ là một chuỗi, như `Channel` của framework (hai trường `full` và `split`).
//     Viết cả hai cho đối xứng: đọc và ghi đi qua cùng một cửa.
//   (Framework: `crates/realtime/src/channel.rs`, struct `Channel`, dòng giống hệt.)
//
//   Chưa thêm thuộc tính này thì serde đọc thẳng chuỗi vào `DeviceToken` mà **không** kiểm
//   tra gì: test `invalid_tokens_are_rejected_while_parsing` sẽ thất bại. Hãy chạy test một
//   lần trước khi thêm để thấy điều đó.
//
//   TEST: `invalid_tokens_are_rejected_while_parsing`, `a_token_is_written_as_a_plain_string`

/// Token của Firebase, đã được kiểm tra. Trường bên trong là riêng tư: code bên ngoài
/// không viết được `DeviceToken("a b".into())`, chỉ tạo được qua `try_from`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct DeviceToken(String);

impl TryFrom<String> for DeviceToken {
    type Error = String;

    /// MỤC ĐÍCH: tạo `DeviceToken` nếu chuỗi hợp lệ.
    ///
    /// VIỆC CẦN LÀM: kiểm tra theo thứ tự, sai ở đâu trả `Err` với **đúng** thông báo đó:
    ///   1. rỗng → `Err("device token is empty".to_string())`
    ///   2. có ký tự khoảng trắng ở bất kỳ đâu (dấu cách, tab, xuống dòng) →
    ///      `Err("device token must not contain whitespace".to_string())`
    ///   3. dài hơn `MAX_TOKEN_BYTES` byte (`value.len()`) →
    ///      `Err(format!("device token is longer than {MAX_TOKEN_BYTES} bytes"))`
    ///   4. hợp lệ → `Ok(DeviceToken(value))`
    ///
    /// GỢI Ý API: `value.chars().any(char::is_whitespace)`
    /// TEST: `try_from_checks_the_rules`
    fn try_from(value: String) -> Result<Self, Self::Error> {
        if value.is_empty() {
            Err("device token is empty".to_string())
        } else if value.contains(char::is_whitespace) {
            Err("device token must not contain whitespace".to_string())
        } else if value.len() > MAX_TOKEN_BYTES {
            Err(format!(
                "device token is longer than {MAX_TOKEN_BYTES} bytes"
            ))
        } else {
            Ok(DeviceToken(value))
        }
    }
}

impl From<DeviceToken> for String {
    /// VIỆC CẦN LÀM: lấy chuỗi bên trong ra: `token.0`.
    fn from(token: DeviceToken) -> Self {
        token.0
    }
}

impl DeviceToken {
    /// VIỆC CẦN LÀM: trả `&self.0` (mượn, không chép).
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Body của request đăng ký thiết bị. ĐÃ ĐỦ THUỘC TÍNH, không sửa.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct RegisterDevice {
    pub token: DeviceToken,
    pub platform: Platform,
    #[serde(default)]
    pub locale: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(json: &str) -> Result<RegisterDevice, serde_json::Error> {
        serde_json::from_str(json)
    }

    #[test]
    fn try_from_checks_the_rules() {
        assert_eq!(
            DeviceToken::try_from("abc:DEF-123_x".to_string()).map(String::from),
            Ok("abc:DEF-123_x".to_string())
        );
        assert_eq!(
            DeviceToken::try_from(String::new()),
            Err("device token is empty".to_string())
        );
        assert_eq!(
            DeviceToken::try_from("a b".to_string()),
            Err("device token must not contain whitespace".to_string())
        );
        assert_eq!(
            DeviceToken::try_from("abc\n".to_string()),
            Err("device token must not contain whitespace".to_string())
        );
        assert_eq!(
            DeviceToken::try_from("x".repeat(MAX_TOKEN_BYTES)).map(|t| t.as_str().len()),
            Ok(MAX_TOKEN_BYTES)
        );
        assert_eq!(
            DeviceToken::try_from("x".repeat(MAX_TOKEN_BYTES + 1)),
            Err("device token is longer than 4096 bytes".to_string())
        );
    }

    #[test]
    fn parses_a_valid_registration() {
        let r = parse(r#"{"token":"tok-1","platform":"android","locale":"vi"}"#).unwrap();
        assert_eq!(r.token.as_str(), "tok-1");
        assert_eq!(r.platform, Platform::Android);
        assert_eq!(r.locale.as_deref(), Some("vi"));

        let r = parse(r#"{"token":"tok-2","platform":"ios"}"#).unwrap();
        assert_eq!(r.platform, Platform::Ios);
        assert_eq!(r.locale, None);
    }

    #[test]
    fn an_unknown_platform_is_rejected() {
        let err = parse(r#"{"token":"tok","platform":"web"}"#).unwrap_err();
        assert!(err.to_string().contains("unknown variant `web`"), "{err}");
    }

    #[test]
    fn invalid_tokens_are_rejected_while_parsing() {
        let err = parse(r#"{"token":"a b","platform":"ios"}"#).unwrap_err();
        assert!(
            err.to_string()
                .contains("device token must not contain whitespace"),
            "{err}"
        );
        let err = parse(r#"{"token":"","platform":"ios"}"#).unwrap_err();
        assert!(err.to_string().contains("device token is empty"), "{err}");
    }

    #[test]
    fn a_token_is_written_as_a_plain_string() {
        let token = DeviceToken::try_from("tok-1".to_string()).unwrap();
        assert_eq!(serde_json::to_string(&token).unwrap(), r#""tok-1""#);
        assert_eq!(serde_json::to_string(&Platform::Ios).unwrap(), r#""ios""#);
    }
}
