//! Bài 3. Lifetime: hàm trả về tham chiếu.
//!
//! Khi hàm trả `&str`, compiler cần biết tham chiếu đó **mượn từ tham số nào**,
//! để đảm bảo dữ liệu gốc còn sống lâu hơn kết quả. Hàm chỉ có một tham số tham chiếu
//! thì compiler tự hiểu. Có từ hai trở lên thì bạn phải nói rõ bằng `'a`.
//!
//! Vì sao quan trọng: một server đọc header, token, path của mỗi request. Trả về
//! `&str` trỏ vào dữ liệu có sẵn thì không phải cấp phát và chép (`String`).
//! Axum làm đúng như vậy: `HeaderMap::get` trả tham chiếu vào request.
//!
//! **File này chưa biên dịch được** (lỗi E0106: thiếu lifetime). Đó là bài tập.
//! 1. Bỏ `//` ở `pub mod lifetimes;` trong lib.rs, chạy `cargo build`, đọc lỗi.
//! 2. Thêm lifetime vào **chữ ký** của `longer` và `header_value`. Không sửa thân `longer`.
//! 3. Viết thân `header_value` và `parse_bearer`.
//!
//! Không sửa phần test. Chạy riêng bài này: cargo test lifetimes

/// Chuỗi dài hơn (đếm ký tự); bằng nhau thì trả `a`.
/// Thân hàm đã đúng, chỉ sửa chữ ký.
pub fn longer<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.chars().count() >= b.chars().count() {
        a
    } else {
        b
    }
}

/// Giá trị của header `name` trong một khối header, mỗi dòng `"Tên: giá trị"`.
/// - Tên so sánh **không phân biệt hoa thường** (`"x-request-id"` khớp `"X-Request-Id"`).
/// - Bỏ khoảng trắng hai đầu của giá trị.
/// - Nhiều dòng cùng tên thì lấy dòng đầu. Không có thì `None`. Dòng không có `:` thì bỏ qua.
///
/// Kết quả trỏ vào `headers`, **không** trỏ vào `name`. Hãy để chữ ký nói đúng điều đó
/// (test cuối file kiểm tra việc này).
pub fn header_value<'a>(headers: &'a str, name: &str) -> Option<&'a str> {
    headers
        .lines()
        .find(|line| {
            line.split_once(':')
                .is_some_and(|(key, _)| key.eq_ignore_ascii_case(name))
        })
        .and_then(|line| line.split_once(':'))
        .map(|(_key, value)| value.trim())
        .filter(|v| !v.is_empty())
}

/// Token trong header `Authorization`.
#[derive(Debug, PartialEq)]
pub struct Bearer<'a> {
    pub token: &'a str,
}

/// `"Bearer abc.def"` → `Some(Bearer { token: "abc.def" })`.
/// - Chữ `Bearer` không phân biệt hoa thường; sau nó là **một** khoảng trắng.
/// - Token bỏ khoảng trắng hai đầu; rỗng hoặc có khoảng trắng ở giữa thì `None`.
/// - Kiểu khác (`"Basic ..."`) hoặc không có token thì `None`.
///
/// `Bearer<'_>`: kết quả mượn từ `header` (tham số tham chiếu duy nhất), compiler tự hiểu.
/// Framework làm việc này ở `rust-backend-framework/crates/auth/src/extractor.rs`.
pub fn parse_bearer(header: &str) -> Option<Bearer<'_>> {
    let (prefix, token) = header.trim().split_once(' ')?;
    if !prefix.eq_ignore_ascii_case("bearer") {
        return None;
    }
    let token = token.trim();
    if token.is_empty() || token.contains(' ') {
        None
    } else {
        Some(Bearer { token })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn longer_counts_characters() {
        assert_eq!(longer("Đi chợ", "abcde"), "Đi chợ");
        assert_eq!(longer("ab", "cd"), "ab");
        assert_eq!(longer("a", "bcd"), "bcd");
    }

    const HEADERS: &str =
        "Host: api.example.com\nX-Request-Id:  abc-123 \nbroken line\nx-request-id: second";

    #[test]
    fn finds_a_header_ignoring_case() {
        assert_eq!(header_value(HEADERS, "host"), Some("api.example.com"));
        assert_eq!(header_value(HEADERS, "X-REQUEST-ID"), Some("abc-123"));
        assert_eq!(header_value(HEADERS, "authorization"), None);
        assert_eq!(header_value(HEADERS, "broken line"), None);
    }

    #[test]
    fn the_header_value_outlives_the_name() {
        let headers = String::from("Authorization: Bearer xyz");
        let value;
        {
            let name = String::from("authorization");
            value = header_value(&headers, &name);
        } // `name` bị hủy ở đây, `headers` vẫn còn
        assert_eq!(value, Some("Bearer xyz"));
    }

    #[test]
    fn parses_bearer_tokens() {
        assert_eq!(
            parse_bearer("Bearer abc.def"),
            Some(Bearer { token: "abc.def" })
        );
        assert_eq!(parse_bearer("bearer  abc "), Some(Bearer { token: "abc" }));
        assert_eq!(parse_bearer("Bearer"), None);
        assert_eq!(parse_bearer("Bearer   "), None);
        assert_eq!(parse_bearer("Bearer a b"), None);
        assert_eq!(parse_bearer("Basic dXNlcjpwYXNz"), None);
        assert_eq!(parse_bearer("Bearerabc"), None);
    }

    #[test]
    fn a_header_feeds_the_token_parser_without_copying() {
        let headers = String::from("Authorization: Bearer xyz\nHost: a");
        let token = header_value(&headers, "authorization")
            .and_then(parse_bearer)
            .map(|b| b.token);
        assert_eq!(token, Some("xyz"));
        // `token` trỏ thẳng vào bộ nhớ của `headers`: không có chuỗi nào được chép.
        let start = headers.as_ptr() as usize;
        let at = token.unwrap().as_ptr() as usize;
        assert!(at >= start && at < start + headers.len());
    }
}
