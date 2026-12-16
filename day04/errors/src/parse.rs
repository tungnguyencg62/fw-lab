//! Bài 1. Đọc một đơn hàng viết bằng chữ, mỗi dòng một sản phẩm:
//!
//! ```text
//! sữa x 2
//! trứng x 10
//! ```
//!
//! Input đến từ người dùng nên có thể sai theo nhiều cách. Mỗi cách sai là một
//! biến thể của enum lỗi, để người gọi biết **chính xác** sai ở đâu, và để
//! API trả được thông báo rõ ràng (422) thay vì sập (500).
//!
//! Luật: không dùng `unwrap`, `expect`, `panic!` ngoài phần test.
//! Không sửa các enum lỗi và phần test.
//! Chạy riêng bài này: cargo test parse

/// Số lượng tối đa của một dòng.
pub const MAX_QTY: u32 = 99;

/// Lỗi của một số lượng. `#[error("...")]` là thông báo khi in lỗi ra (`to_string()`).
#[derive(Debug, PartialEq, thiserror::Error)]
pub enum QtyError {
    #[error("số lượng trống")]
    Empty,
    #[error("'{0}' không phải số nguyên dương")]
    NotANumber(String),
    #[error("số lượng phải lớn hơn 0")]
    Zero,
    #[error("số lượng tối đa là {max}")]
    TooLarge { max: u32 },
}

/// Lỗi của một dòng.
#[derive(Debug, PartialEq, thiserror::Error)]
pub enum LineError {
    #[error("thiếu ' x ' giữa tên và số lượng")]
    MissingSeparator,
    #[error("tên sản phẩm trống")]
    EmptyName,
    /// `#[from]` sinh sẵn `impl From<QtyError> for LineError`. Nhờ vậy, trong
    /// một hàm trả `Result<_, LineError>`, viết `parse_qty(s)?` là đủ: `?` tự đổi
    /// `QtyError` thành `LineError::Qty(...)`.
    #[error(transparent)]
    Qty(#[from] QtyError),
}

/// Lỗi của cả đơn hàng: dòng nào (đếm từ 1) và lỗi gì.
#[derive(Debug, PartialEq, thiserror::Error)]
#[error("dòng {line}: {source}")]
pub struct OrderError {
    pub line: usize,
    pub source: LineError,
}

/// Số lượng từ chuỗi. Bỏ khoảng trắng hai đầu trước khi đọc.
///
/// | Input        | Kết quả                                      |
/// |--------------|----------------------------------------------|
/// | `" 3 "`      | `Ok(3)`                                      |
/// | `""`, `"  "` | `Err(Empty)`                                 |
/// | `"ba"`, `"-1"`, `"2.5"` | `Err(NotANumber("ba"))` (chuỗi đã bỏ khoảng trắng) |
/// | `"0"`        | `Err(Zero)`                                  |
/// | `"100"`      | `Err(TooLarge { max: 99 })`                  |
/// | `"99999999999"` (vượt u32) | `Err(TooLarge { max: 99 })`    |
///
/// Vì sao quan trọng: đây đúng là việc validation của API (422 `validation_failed`).
/// Input lạ không bao giờ được làm server sập.
pub fn parse_qty(input: &str) -> Result<u32, QtyError> {
    let input = input.trim();
    if input.is_empty() {
        return Err(QtyError::Empty);
    }
    let quantity: u64 = if input.contains(char::is_whitespace) {
        match input.split_whitespace().find_map(|p| p.parse::<u64>().ok()) {
            Some(q) => q,
            None => return Err(QtyError::NotANumber(input.to_string())),
        }
    } else {
        match input.parse::<u64>() {
            Ok(q) => q,
            Err(_) => return Err(QtyError::NotANumber(input.to_string())),
        }
    };
    if quantity == 0 {
        Err(QtyError::Zero)
    } else if quantity > MAX_QTY as u64 {
        Err(QtyError::TooLarge { max: MAX_QTY })
    } else {
        Ok(quantity as u32)
    }
}

/// Một dòng `"<tên> x <số lượng>"`. Tách ở ` x ` **cuối cùng**, để tên có chữ " x " vẫn đúng
/// (ví dụ `"hộp x lớn x 2"` là tên `"hộp x lớn"`, số lượng 2).
/// Bỏ khoảng trắng hai đầu của tên.
///
/// Dùng `?` để gọi `parse_qty`; không viết `match` cho lỗi của nó.
pub fn parse_line(line: &str) -> Result<(String, u32), LineError> {
    if !line.contains(" x ") {
        return Err(LineError::MissingSeparator);
    }

    let line = line.trim();

    let result = line.rsplit_once(" x ");
    match result {
        Some((name, qty_str)) => {
            let name = name.trim();
            if name.trim().is_empty() {
                Err(LineError::EmptyName)
            } else {
                let qty = parse_qty(qty_str)?;
                Ok((name.to_string(), qty))
            }
        }
        None => {
            if line.strip_prefix("x ").is_some() {
                Err(LineError::EmptyName)
            } else {
                Err(LineError::Qty(QtyError::Empty))
            }
        }
    }
}

/// Cả đơn hàng. Bỏ qua dòng trống (hoặc chỉ có khoảng trắng).
/// Gặp dòng sai đầu tiên thì dừng và trả `OrderError` với số dòng (đếm từ 1, **tính cả dòng trống**).
pub fn parse_order(text: &str) -> Result<Vec<(String, u32)>, OrderError> {
    let order_list = text.lines().enumerate();
    let mut result = Vec::new();
    for (line_number, line) in order_list {
        if line.trim().is_empty() {
            continue;
        }
        match parse_line(line) {
            Ok(item) => result.push(item),
            Err(e) => {
                return Err(OrderError {
                    line: line_number + 1,
                    source: e,
                });
            }
        }
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn qty_ok() {
        assert_eq!(parse_qty("3"), Ok(3));
        assert_eq!(parse_qty(" 99 "), Ok(99));
    }

    #[test]
    fn qty_errors() {
        assert_eq!(parse_qty(""), Err(QtyError::Empty));
        assert_eq!(parse_qty("   "), Err(QtyError::Empty));
        assert_eq!(
            parse_qty("99999999999999999999999"),
            Err(QtyError::NotANumber("99999999999999999999999".into()))
        );
        assert_eq!(parse_qty(" ba "), Err(QtyError::NotANumber("ba".into())));
        assert_eq!(parse_qty("-1"), Err(QtyError::NotANumber("-1".into())));
        assert_eq!(parse_qty("2.5"), Err(QtyError::NotANumber("2.5".into())));
        assert_eq!(parse_qty("0"), Err(QtyError::Zero));
        assert_eq!(parse_qty("100"), Err(QtyError::TooLarge { max: MAX_QTY }));
        assert_eq!(
            parse_qty("99999999999"),
            Err(QtyError::TooLarge { max: MAX_QTY })
        );
    }

    #[test]
    fn qty_error_messages() {
        assert_eq!(QtyError::Zero.to_string(), "số lượng phải lớn hơn 0");
        assert_eq!(
            QtyError::TooLarge { max: 99 }.to_string(),
            "số lượng tối đa là 99"
        );
    }

    #[test]
    fn line_ok() {
        assert_eq!(parse_line("sữa x 2"), Ok(("sữa".into(), 2)));
        assert_eq!(parse_line("  bánh mì   x  1 "), Ok(("bánh mì".into(), 1)));
        assert_eq!(parse_line("hộp x lớn x 2"), Ok(("hộp x lớn".into(), 2)));
        assert_eq!(parse_line("rau x 3 xanh"), Ok(("rau".into(), 3)));
    }

    #[test]
    fn line_errors() {
        assert_eq!(parse_line("sữa 2"), Err(LineError::MissingSeparator));
        assert_eq!(parse_line(" x 2"), Err(LineError::EmptyName));
        assert_eq!(parse_line("sữa x 0"), Err(LineError::Qty(QtyError::Zero)));
        assert_eq!(parse_line("sữa x "), Err(LineError::Qty(QtyError::Empty)));
    }

    #[test]
    fn order_ok_and_blank_lines_skipped() {
        let text = "sữa x 2\n\n  \ntrứng x 10\n";
        assert_eq!(
            parse_order(text),
            Ok(vec![("sữa".into(), 2), ("trứng".into(), 10)])
        );
        assert_eq!(parse_order(""), Ok(vec![]));
    }

    #[test]
    fn order_reports_the_first_bad_line() {
        let text = "sữa x 2\n\ntrứng x 0\nmuối\n";
        let err = parse_order(text).unwrap_err();
        assert_eq!(
            err,
            OrderError {
                line: 3,
                source: LineError::Qty(QtyError::Zero)
            }
        );
        assert_eq!(err.to_string(), "dòng 3: số lượng phải lớn hơn 0");
    }
}
