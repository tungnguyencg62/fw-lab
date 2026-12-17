# Ngày 5: báo cáo
Bắt đầu: hh:mm    Kết thúc: hh:mm

## Sửa Ngày 3, 4
- Test `adding_again_after_take_starts_from_zero` sau khi sửa: khi `take` bị phá (không xóa khỏi giỏ), **test này** báo gì?
tôi sửa take thành self.items.iter().find(|item| item.name == name).cloned()
2 hàm bị lỗi adding_again_after_take_starts_from_zero
assertion `left == right` failed
  left: 7
 right: 5
take_removes_the_item
assertion `left == right` failed
  left: Some(Item { name: "sữa", qty: 2 })
 right: None

- `parse_line("rau x 3 xanh")` trước và sau khi sửa trả gì?

tôi Sửa Ngày 3–4 xong
Rustlings xong modules, hashmaps, options

## Bài 1 (clock.rs)
- Vì sao cache cần nhận đồng hồ từ ngoài thay vì tự gọi `Instant::now()`: dễ test

## Bài 2 (priced.rs)
- Dòng `let mixed = vec![milk(2), repair()];` báo lỗi gì, vì sao: Error: expected Product, found Service
vì khi không chú thích kiểu rõ ràng thì milk(2) đầu tiên trong vector sẽ là kiểu của mixed
- Khi nào bạn chọn generic, khi nào chọn `dyn`:
generic: tránh lặp lại code với logic giống nhau
dyn: Cần lưu nhiều kiểu khác nhau trong cùng một Vec hoặc HashMap
## Bài 3 (lifetimes.rs)
- Chữ ký cuối cùng của `header_value`:pub fn header_value<'a>(headers: &'a str, name: &str) -> Option<&'a str>
- Nếu dùng chung một `'a` cho cả `headers` và `name`, test nào hỏng, lỗi gì: the_header_value_outlives_the_name lỗi Error: `name` does not live long enough
borrowed value does not live long enough
lifetimes.rs(104, 9): `name` dropped here while still borrowed
lifetimes.rs(102, 17): binding `name` declared here
mod.rs(45, 16): borrow later used here

## Gợi ý đã dùng
-
