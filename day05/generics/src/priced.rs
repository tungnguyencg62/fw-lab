//! Bài 2. Generic hay `dyn`?
//!
//! - `fn total<T: Priced>(items: &[T])`: generic. Mọi phần tử **cùng một kiểu** T.
//!   Compiler sinh một bản `total` riêng cho mỗi kiểu được dùng, nên chạy nhanh nhất.
//! - `fn total_mixed(items: &[Box<dyn Priced>])`: `dyn`. Các phần tử **khác kiểu nhau**
//!   được trong cùng một danh sách. Mỗi lần gọi method phải tra bảng hàm (vtable), chậm hơn một chút.
//!
//! Trong framework: các module (`NotesModule`, `TasksModule`...) là những kiểu khác nhau
//! nhưng phải nằm trong cùng một danh sách, nên framework giữ chúng dạng `dyn Module`.
//!
//! Thay mỗi `todo!()` bằng code. Không sửa phần test.
//! Chạy riêng bài này: cargo test priced

pub trait Priced {
    fn name(&self) -> &str;

    /// Giá trước thuế, đơn vị đồng.
    fn price(&self) -> u64;

    /// Giá sau thuế VAT 10%, làm tròn xuống.
    ///
    /// Đây là **method mặc định**: viết thân hàm ngay trong trait. Kiểu nào cài `Priced`
    /// mà không viết lại `price_with_vat` thì dùng bản này; kiểu nào cần khác thì viết đè.
    fn price_with_vat(&self) -> u64 {
        self.price() * 11 / 10
    }
}

/// Hàng hóa: giá = đơn giá × số lượng. VAT 10% (dùng method mặc định).
#[derive(Debug, Clone, PartialEq)]
pub struct Product {
    pub name: String,
    pub unit_price: u64,
    pub qty: u64,
}

/// Dịch vụ: giá = số giờ × giá mỗi giờ. VAT **8%** (viết đè `price_with_vat`).
#[derive(Debug, Clone, PartialEq)]
pub struct Service {
    pub name: String,
    pub hours: u64,
    pub hourly_rate: u64,
}

impl Priced for Product {
    fn name(&self) -> &str {
        self.name.as_str()
    }

    fn price(&self) -> u64 {
        self.unit_price * self.qty
    }
}

impl Priced for Service {
    fn name(&self) -> &str {
        self.name.as_str()
    }

    fn price(&self) -> u64 {
        self.hours * self.hourly_rate
    }

    fn price_with_vat(&self) -> u64 {
        self.price() * 108 / 100
    }
}

/// `1234567` → `"1.234.567 đ"`, `999` → `"999 đ"`, `0` → `"0 đ"`.
pub fn format_vnd(amount: u64) -> String {
    if amount == 0 {
        return "0 đ".into();
    }
    let digits = amount.to_string();
    let mut result = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            result.push('.');
        }
        result.push(c);
    }
    result.push_str(" đ");
    result
}

/// `"Sữa: 50.000 đ (sau thuế 55.000 đ)"`.
///
/// `item: &impl Priced` là cách viết ngắn của `fn describe<T: Priced>(item: &T)`.
pub fn describe(item: &impl Priced) -> String {
    format!(
        "{}: {} (sau thuế {})",
        item.name(),
        format_vnd(item.price()),
        format_vnd(item.price_with_vat())
    )
}

/// Tổng giá sau thuế.
pub fn total<T: Priced>(items: &[T]) -> u64 {
    items.iter().map(Priced::price_with_vat).sum()
}

/// Món rẻ nhất theo giá sau thuế. Bằng nhau thì lấy món đứng trước. Rỗng thì `None`.
pub fn cheapest<T: Priced>(items: &[T]) -> Option<&T> {
    items.iter().min_by_key(|item| item.price_with_vat())
}

/// Tổng giá sau thuế của một danh sách lẫn hàng hóa và dịch vụ.
pub fn total_mixed(items: &[Box<dyn Priced>]) -> u64 {
    items.iter().map(|item| item.price_with_vat()).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn milk(qty: u64) -> Product {
        Product {
            name: "Sữa".into(),
            unit_price: 25_000,
            qty,
        }
    }

    fn repair() -> Service {
        Service {
            name: "Sửa máy".into(),
            hours: 2,
            hourly_rate: 150_000,
        }
    }

    #[test]
    fn prices_and_vat() {
        assert_eq!(milk(2).price(), 50_000);
        assert_eq!(milk(2).price_with_vat(), 55_000);
        assert_eq!(repair().price(), 300_000);
        assert_eq!(repair().price_with_vat(), 324_000); // 8%, không phải 10%
    }

    #[test]
    fn vat_rounds_down() {
        let p = Product {
            name: "Kẹo".into(),
            unit_price: 999,
            qty: 1,
        };
        assert_eq!(p.price_with_vat(), 1_098); // 1098,9 làm tròn xuống
    }

    #[test]
    fn formats_vietnamese_dong() {
        assert_eq!(format_vnd(0), "0 đ");
        assert_eq!(format_vnd(999), "999 đ");
        assert_eq!(format_vnd(1_000), "1.000 đ");
        assert_eq!(format_vnd(55_000), "55.000 đ");
        assert_eq!(format_vnd(1_234_567), "1.234.567 đ");
    }

    #[test]
    fn describes_any_priced_thing() {
        assert_eq!(describe(&milk(2)), "Sữa: 50.000 đ (sau thuế 55.000 đ)");
        assert_eq!(
            describe(&repair()),
            "Sửa máy: 300.000 đ (sau thuế 324.000 đ)"
        );
    }

    #[test]
    fn total_and_cheapest_of_one_kind() {
        let cart = vec![milk(2), milk(1), milk(1)];
        assert_eq!(total(&cart), 55_000 + 27_500 + 27_500);
        // Hai món rẻ nhất bằng giá: lấy món đứng trước (vị trí 1, không phải 2).
        let cheapest = cheapest(&cart).unwrap();
        assert!(std::ptr::eq(cheapest, &cart[1]));
        assert_eq!(super::cheapest::<Product>(&[]), None);
    }

    #[test]
    fn total_of_mixed_kinds_needs_dyn() {
        let items: Vec<Box<dyn Priced>> = vec![Box::new(milk(2)), Box::new(repair())];
        assert_eq!(total_mixed(&items), 55_000 + 324_000);

        // Thử bỏ `//` ở dòng dưới: vì sao không biên dịch được? Ghi vào BAO_CAO.md rồi để lại `//`.
        // let mixed:  = vec![milk(2), repair()];
    }
}
