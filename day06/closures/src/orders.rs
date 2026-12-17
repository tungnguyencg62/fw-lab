//! Bài 1. Báo cáo doanh thu, viết bằng iterator.
//!
//! Bối cảnh: một API quản trị có route `GET /v1/admin/reports` trả doanh thu.
//! Dữ liệu là danh sách đơn hàng; mỗi đơn có nhiều dòng sản phẩm.
//!
//! THỨ TỰ LÀM (mỗi hàm một lần, chạy test của hàm đó rồi mới sang hàm sau):
//!   1. `Order::total`             → cargo test total_of
//!   2. `paid_revenue`             → cargo test paid_revenue
//!   3. `revenue_by_customer`      → cargo test by_customer
//!   4. `page`                     → cargo test page_
//!
//!   Cuối cùng: cargo test orders  (mọi test của bài)
//!
//! LUẬT: không dùng vòng `for`/`while`. Dùng các method của iterator:
//!   `.iter()`, `.filter(...)`, `.map(...)`, `.sum()`, `.fold(...)`, `.collect()`.
//!   (Ngày 2 bạn đã dùng tất cả các method này trong `top_words`.)

use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// Chưa thanh toán: không tính doanh thu.
    Pending,
    /// Đã thanh toán: tính doanh thu.
    Paid,
    /// Đã hủy: không tính doanh thu.
    Cancelled,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    pub product: String,
    pub qty: u64,
    /// Đơn giá, đơn vị đồng.
    pub unit_price: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Order {
    pub id: u64,
    pub customer: String,
    pub status: Status,
    pub lines: Vec<Line>,
}

impl Order {
    /// MỤC ĐÍCH: tổng tiền của một đơn.
    ///
    /// VIỆC CẦN LÀM:
    ///   1. Đi qua mọi dòng trong `self.lines`.
    ///   2. Mỗi dòng: tiền = `qty * unit_price`.
    ///   3. Cộng hết lại và trả về. Đơn không có dòng nào thì trả 0.
    ///
    /// VÍ DỤ: dòng (sữa, 2 × 25.000) và (trứng, 10 × 3.000) → 50.000 + 30.000 = 80.000
    ///
    /// TEST: `total_of_one_order`, `total_of_an_empty_order`
    /// GỢI Ý API: `.iter()`, `.map(|line| ...)`, `.sum()`
    pub fn total(&self) -> u64 {
        if self.lines.is_empty() {
            0
        } else {
            self.lines
                .iter()
                .map(|line| line.qty * line.unit_price)
                .sum()
        }
    }
}

/// MỤC ĐÍCH: tổng doanh thu, chỉ tính đơn đã thanh toán.
///
/// VIỆC CẦN LÀM:
///   1. Giữ lại các đơn có `status == Status::Paid` (bỏ `Pending` và `Cancelled`).
///   2. Lấy `total()` của từng đơn còn lại (dùng hàm bạn vừa viết ở trên).
///   3. Cộng lại.
///
/// VÍ DỤ: xem hàm `sample()` trong phần test: đơn 1 (Paid, 80.000), đơn 2 (Pending),
///        đơn 3 (Paid, 30.000), đơn 4 (Cancelled) → 80.000 + 30.000 = 110.000
///
/// TEST: `paid_revenue_skips_pending_and_cancelled`
/// GỢI Ý API: `.filter(|o| ...)`, `.map(Order::total)` hoặc `.map(|o| o.total())`, `.sum()`
pub fn paid_revenue(orders: &[Order]) -> u64 {
    orders
        .iter()
        .filter(|o| o.status == Status::Paid)
        .map(Order::total)
        .sum()
}

/// MỤC ĐÍCH: doanh thu (đơn đã thanh toán) của từng khách hàng.
///
/// VIỆC CẦN LÀM:
///   1. Giữ lại các đơn `Paid`.
///   2. Tạo một `BTreeMap` rỗng. Với mỗi đơn: cộng `total()` của đơn vào giá trị
///      ứng với khóa `o.customer` (khóa chưa có thì bắt đầu từ 0).
///   3. Trả map đó. Khách chỉ có đơn chưa thanh toán thì **không** xuất hiện trong map.
///
/// VỀ KIỂU TRẢ VỀ: khóa là `&str` trỏ vào `customer` của chính các đơn trong `orders`,
///   nên không phải chép tên khách hàng (giống `header_value` của Ngày 5).
///   Lấy khóa bằng `o.customer.as_str()`.
///
/// VÍ DỤ: với `sample()`: {"An": 80.000 + 30.000 = 110.000}. Bình chỉ có đơn Pending và
///        Cancelled nên không có trong map.
///
/// TEST: `revenue_by_customer_counts_paid_orders_only`
/// GỢI Ý API: `.fold(BTreeMap::new(), |mut map, o| { ...; map })`,
///            `*map.entry(khóa).or_insert(0) += số_tiền;` (đúng như `top_words` Ngày 2)
pub fn revenue_by_customer(orders: &[Order]) -> BTreeMap<&str, u64> {
    orders
        .iter()
        .filter(|o| o.status == Status::Paid)
        .fold(BTreeMap::new(), |mut map, o| {
            *map.entry(o.customer.as_str()).or_insert(0) += o.total();
            map
        })
}

/// MỤC ĐÍCH: lấy một trang của danh sách (phân trang), như `?page=2&per_page=10` của API.
///
/// VIỆC CẦN LÀM:
///   1. `page` đếm từ 1. Nếu `page == 0` hoặc `per_page == 0` thì trả slice rỗng `&[]`.
///   2. Vị trí bắt đầu: `start = (page - 1) * per_page`.
///      Nếu `start >= orders.len()` (trang vượt quá dữ liệu) thì trả `&[]`.
///   3. Vị trí kết thúc: `end = start + per_page`, nhưng **không vượt quá** `orders.len()`
///      (trang cuối có thể thiếu phần tử).
///   4. Trả `&orders[start..end]`. Không chép phần tử nào.
///
/// VÍ DỤ: 5 đơn, per_page = 2:
///   page 1 → đơn [0, 1];  page 2 → [2, 3];  page 3 → [4];  page 4 → [];  page 0 → []
///
/// VÌ SAO QUAN TRỌNG: `page` và `per_page` do người dùng gửi lên. Viết `&orders[start..end]`
///   mà không kiểm tra thì `?page=999` làm server **panic** (index out of range).
///   Còn `?page=0` làm `page - 1` tràn số (`usize` không có số âm), cũng panic.
///
/// TEST: `page_splits_the_list`, `page_out_of_range_is_empty_not_a_panic`
/// GỢI Ý API: `start.min(...)` / `end.min(orders.len())`, hoặc `orders.get(start..end)`
///            (trả `None` thay vì panic). Đây là bài duy nhất được dùng `if`.
pub fn page(orders: &[Order], page: usize, per_page: usize) -> &[Order] {
    if page == 0 || per_page == 0 {
        return &[];
    }

    let Some(start) = (page - 1).checked_mul(per_page) else {
        return &[];
    };
    if start >= orders.len() {
        return &[];
    }

    // let end = start + per_page;
    let end = start.saturating_add(per_page).min(orders.len());

    orders.get(start..end).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(product: &str, qty: u64, unit_price: u64) -> Line {
        Line {
            product: product.into(),
            qty,
            unit_price,
        }
    }

    fn order(id: u64, customer: &str, status: Status, lines: Vec<Line>) -> Order {
        Order {
            id,
            customer: customer.into(),
            status,
            lines,
        }
    }

    fn sample() -> Vec<Order> {
        vec![
            order(
                1,
                "An",
                Status::Paid,
                vec![line("sữa", 2, 25_000), line("trứng", 10, 3_000)],
            ),
            order(2, "Bình", Status::Pending, vec![line("sữa", 1, 25_000)]),
            order(3, "An", Status::Paid, vec![line("bánh mì", 3, 10_000)]),
            order(4, "Bình", Status::Cancelled, vec![line("muối", 1, 5_000)]),
        ]
    }

    #[test]
    fn total_of_one_order() {
        assert_eq!(sample()[0].total(), 80_000);
    }

    #[test]
    fn total_of_an_empty_order() {
        assert_eq!(order(9, "An", Status::Paid, vec![]).total(), 0);
    }

    #[test]
    fn paid_revenue_skips_pending_and_cancelled() {
        assert_eq!(paid_revenue(&sample()), 110_000);
        assert_eq!(paid_revenue(&[]), 0);
    }

    #[test]
    fn revenue_by_customer_counts_paid_orders_only() {
        let orders = sample();
        let by = revenue_by_customer(&orders);
        assert_eq!(by.get("An"), Some(&110_000));
        assert_eq!(by.get("Bình"), None);
        assert_eq!(by.len(), 1);
    }

    fn ids(orders: &[Order]) -> Vec<u64> {
        orders.iter().map(|o| o.id).collect()
    }

    #[test]
    fn page_splits_the_list() {
        let mut orders = sample();
        orders.push(order(5, "Chi", Status::Paid, vec![]));
        assert_eq!(ids(page(&orders, 1, 2)), vec![1, 2]);
        assert_eq!(ids(page(&orders, 2, 2)), vec![3, 4]);
        assert_eq!(ids(page(&orders, 3, 2)), vec![5]);
        assert_eq!(ids(page(&orders, 1, 10)), vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn page_out_of_range_is_empty_not_a_panic() {
        let orders = sample();
        assert!(page(&orders, 3, 2).is_empty());
        assert!(page(&orders, 999, 2).is_empty());
        assert!(page(&orders, 0, 2).is_empty());
        assert!(page(&orders, 1, 0).is_empty());
        assert!(page(&[], 1, 10).is_empty());
    }
}
