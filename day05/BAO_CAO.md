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

## Bài 1 (clock.rs)
- Vì sao cache cần nhận đồng hồ từ ngoài thay vì tự gọi `Instant::now()`:

## Bài 2 (priced.rs)
- Dòng `let mixed = vec![milk(2), repair()];` báo lỗi gì, vì sao:
- Khi nào bạn chọn generic, khi nào chọn `dyn`:

## Bài 3 (lifetimes.rs)
- Chữ ký cuối cùng của `header_value`:
- Nếu dùng chung một `'a` cho cả `headers` và `name`, test nào hỏng, lỗi gì:

## Gợi ý đã dùng
-
