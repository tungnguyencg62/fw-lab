//! Bài 2. Ba cách một method nhận `self`:
//!
//! - `&self`     đọc giỏ hàng.
//! - `&mut self` sửa giỏ hàng.
//! - `self`      dùng hết giỏ hàng: sau khi gọi, biến giỏ hàng không dùng được nữa.
//!
//! Thay mỗi `todo!()` bằng code. Không sửa các test có sẵn.
//! Chạy riêng bài này: cargo test cart

#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub name: String,
    pub qty: u32,
}

#[derive(Debug, Default)]
pub struct Cart {
    items: Vec<Item>,
}

impl Cart {
    pub fn new() -> Self {
        Self { items: vec![] }
    }

    /// Thêm `qty` sản phẩm `name`. Sản phẩm đã có thì cộng dồn số lượng.
    /// `qty == 0` thì không làm gì (không tạo dòng có số lượng 0).
    ///
    /// Vì sao `name: &str` mà không phải `String`: người gọi đang có `&str`
    /// (ví dụ lấy từ JSON) không phải tạo `String` mới khi sản phẩm đã có trong giỏ.
    /// Chỉ khi thêm sản phẩm mới mới cần tạo `String`.
    pub fn add(&mut self, name: &str, qty: u32) {
        if qty == 0 {
            return;
        }
        for item in self.items.iter_mut() {
            if item.name == name {
                item.qty += qty;
                return;
            }
        }
        self.items.push(Item {
            name: name.to_string(),
            qty,
        });
    }

    /// Tổng số lượng mọi sản phẩm.
    pub fn total_qty(&self) -> u32 {
        self.items.iter().map(|i| i.qty).sum()
    }

    /// Số lượng của một sản phẩm; không có thì 0.
    pub fn qty_of(&self, name: &str) -> u32 {
        self.items
            .iter()
            .find(|i| i.name == name)
            .map(|i| i.qty)
            .unwrap_or(0)
    }

    /// Lấy hẳn một sản phẩm ra khỏi giỏ và trả nó cho người gọi. Không có thì `None`.
    pub fn take(&mut self, name: &str) -> Option<Item> {
        // self.items.iter().find(|item| item.name == name).cloned()
        let index = self.items.iter().position(|i| i.name == name)?;
        Some(self.items.remove(index))
    }

    /// Thanh toán: trả mọi sản phẩm, xếp theo tên tăng dần. Giỏ bị dùng hết.
    pub fn checkout(self) -> Vec<Item> {
        let mut item_list = self.items;
        item_list.sort_by(|a, b| a.name.cmp(&b.name));
        item_list
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(name: &str, qty: u32) -> Item {
        Item {
            name: name.to_string(),
            qty,
        }
    }

    #[test]
    fn a_new_cart_is_empty() {
        let cart = Cart::new();
        assert_eq!(cart.total_qty(), 0);
        assert_eq!(cart.qty_of("sữa"), 0);
    }

    #[test]
    fn adding_the_same_item_adds_up() {
        let mut cart = Cart::new();
        cart.add("sữa", 2);
        cart.add("trứng", 10);
        cart.add("sữa", 1);
        assert_eq!(cart.qty_of("sữa"), 3);
        assert_eq!(cart.qty_of("trứng"), 10);
        assert_eq!(cart.total_qty(), 13);
    }

    #[test]
    fn adding_zero_does_nothing() {
        let mut cart = Cart::new();
        cart.add("sữa", 0);
        assert_eq!(cart.checkout(), vec![]);
    }

    #[test]
    fn take_removes_the_item() {
        let mut cart = Cart::new();
        cart.add("sữa", 2);
        cart.add("trứng", 10);
        assert_eq!(cart.take("sữa"), Some(item("sữa", 2)));
        assert_eq!(cart.take("sữa"), None);
        assert_eq!(cart.total_qty(), 10);
    }

    #[test]
    fn checkout_sorts_by_name() {
        let mut cart = Cart::new();
        cart.add("trứng", 10);
        cart.add("bánh mì", 1);
        cart.add("sữa", 2);
        assert_eq!(
            cart.checkout(),
            vec![item("bánh mì", 1), item("sữa", 2), item("trứng", 10)]
        );
        // Thử bỏ `//` ở dòng dưới: vì sao không biên dịch được? Ghi vào BAO_CAO.md rồi để lại `//`.
        // cart.add("muối", 1);
    }

    // ---------------------------------------------------------------
    // Bài 4: test của bạn. Xóa dòng `todo!()` và viết test theo mô tả.
    // ---------------------------------------------------------------

    /// Thêm "sữa" 2 cái, `take` sữa ra, rồi thêm "sữa" 5 cái.
    /// Kiểm tra: số lượng sữa là 5 (không phải 7), và tổng số lượng là 5.
    #[test]
    fn adding_again_after_take_starts_from_zero() {
        let mut cart = Cart::new();
        cart.add("sữa", 2);
        cart.take("sữa");
        cart.add("sữa", 5);
        assert_eq!(cart.qty_of("sữa"), 5);
    }
}
