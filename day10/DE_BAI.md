# Ngày 10: bài kiểm tra cuối Giai đoạn 1

Cùng ba bài của Ngày 2, nhưng lần này phải làm **đầy đủ**, kể cả phần Ngày 2 còn bỏ dở
(test không `sleep`, `FileStore` có lỗi I/O, `dyn`).

**Khác với Ngày 3–9: không có test viết sẵn.** Bạn tự viết test. Đây là kỹ năng
Ngày 2 còn thiếu nhiều nhất. Khi bạn nộp, tôi sẽ chạy thêm một bộ test riêng của tôi
(bạn không thấy trước) trên code của bạn, để xem test của bạn có bỏ sót gì không.

## Luật

- Giới hạn **2 giờ 30 phút**. Ghi giờ bắt đầu và kết thúc vào `BAO_CAO.md`. Hết giờ thì
  dừng, nộp phần đã làm. Làm không xong không sao: kết quả là để biết cần ôn gì.
- **Không** mở code của các ngày trước, không xem repo framework, không dùng AI (tắt
  autocomplete AI trong editor).
- Được dùng: https://doc.rust-lang.org/std/, https://docs.rs, The Rust Book,
  thông báo lỗi của compiler, rust-analyzer.
- Không sửa chữ ký các mục `pub` đã có trong `src/`. Được thêm field, struct, hàm
  riêng tư, biến thể lỗi.
- Không `unwrap`, `expect`, `panic!` ngoài code test (trừ `expect` có lý do rõ như Ngày 9).

## Bài 1. `top_words` (`src/words.rs`), khoảng 20 phút

`top_words(text, n)`: `n` từ xuất hiện nhiều nhất, kèm số lần.

- Mọi ký tự không phải chữ hoặc số là dấu phân cách.
- Không phân biệt hoa thường; kết quả viết thường.
- Số lần giảm dần; bằng nhau thì theo từ tăng dần.
- `n` lớn hơn số từ thì trả tất cả; `n == 0` hoặc không có từ nào thì `[]`.

| Đầu vào | Kết quả |
|---|---|
| `("Đi chợ, đi CHỢ! đi", 5)` | `[("đi", 3), ("chợ", 2)]` |
| `("b a b a c", 2)` | `[("a", 2), ("b", 2)]` |
| `("", 3)`, `("xin chào", 0)`, `("!!! ...", 3)` | `[]` |
| `("rust2024 rust 2024", 10)` | `[("2024", 1), ("rust", 1), ("rust2024", 1)]` |
| `("a\tb\nb,,a;;a", 1)` | `[("a", 3)]` |

**Test bắt buộc:** ít nhất 4 test, phủ các dòng của bảng.

## Bài 2. `Cache` (`src/cache.rs`), khoảng 50 phút

Cache có hạn sống, nhận đồng hồ từ ngoài (trait `Clock` đã có sẵn).

| Method | Hành vi |
|---|---|
| `new(ttl, clock)` | Cache rỗng |
| `insert(k, v)` | Thêm; khóa đã có thì ghi đè và **tính lại hạn** từ bây giờ |
| `get(&k)` | `None` nếu không có hoặc đã hết hạn. Hết hạn khi `now >= lúc thêm + ttl` |
| `remove(&k)` | Lấy ra và xóa; trả cả giá trị đã hết hạn (nếu chưa bị dọn) |
| `purge_expired()` | Xóa mọi phần tử hết hạn, trả số đã xóa |

- Phải dùng được với `K = u64` và `K = String`. Thêm ràng buộc cho `K` vào `impl`.
- Mỗi method chỉ hỏi đồng hồ **một lần** (không hỏi lại cho từng phần tử).
- Viết `SystemClock::now`.

**Test bắt buộc** (không `sleep`; tự viết một đồng hồ giả trong `mod tests`):
1. Thêm rồi lấy ngay: có.
2. Còn 1 ms là hết hạn: có; đúng lúc hết hạn: `None`.
3. `insert` lại một khóa sắp hết hạn: hạn được tính lại.
4. `purge_expired` trả đúng số và giữ phần tử còn hạn.
5. Một test với `K = String`.

**Gợi ý duy nhất:** đồng hồ giả nằm **trong** cache (cache sở hữu nó). Test muốn tua đồng
hồ sau khi đã đưa cho cache thì đồng hồ phải được dùng chung. Ngày 5 và Ngày 6 có hai cách.

## Bài 3. `NoteStore` (`src/store.rs`), khoảng 70 phút

Trait `NoteStore` đã có sẵn. Viết:

**`StoreError`**: các biến thể lỗi của bạn; phải cài `std::error::Error` (dùng `thiserror`).

**`MemoryStore`**:
- id bắt đầu từ 1, tăng dần, **không bao giờ dùng lại**, kể cả sau khi xóa.
- `list()` theo id tăng dần.
- `remove` trả `Ok(true)` nếu đã xóa, `Ok(false)` nếu không có.

**`FileStore`**: như `MemoryStore`, và lưu xuống file ở `path`.
- `open` khi file chưa có: store rỗng, **không** tạo file.
- `open` khi file có: đọc lại mọi note; id mới tiếp tục sau id lớn nhất đã có.
- File hỏng (không đọc được nội dung) → `open` trả `Err`.
- Ghi lỗi (ví dụ thư mục không tồn tại) → `insert`/`remove` trả `Err`; bộ nhớ và file
  phải vẫn khớp nhau (note không được "có trong bộ nhớ mà không có trong file").
- Định dạng file tùy bạn.

**Hai hàm:**
- `titles(store)`: tiêu đề theo thứ tự id.
- `add_many(store, titles)`: thêm lần lượt, trả các id theo thứ tự. Gặp lỗi thì dừng và trả lỗi.

**Test bắt buộc:**
1. **Một** hàm kiểm tra chung nhận `&mut dyn NoteStore`, gọi từ hai test (một cho mỗi store).
   Kiểm tra: id không dùng lại sau khi xóa, `get` đúng note, `list` đúng thứ tự, `remove` hai lần.
2. `FileStore`: mở lại thấy note cũ, id tiếp tục.
3. `FileStore`: file chưa có thì rỗng và không tạo file.
4. `FileStore`: file hỏng thì `open` lỗi.
5. `FileStore`: ghi lỗi thì trả `Err`, không panic.
6. `titles` và `add_many` (với `dyn`).

## Kiểm tra cuối

```sh
cd /media/tungnguyen/DuLieu22/bt/rust/projects/download_git/rust-order-1-main/fw-lab/day10/retest
cargo fmt
cargo clippy --all-targets -- -D warnings
cargo test
```

## Sau khi hết giờ: tự phá test (20 phút, không tính vào 2 giờ 30)

Chọn **3** test của bạn. Với mỗi test, sửa sai code một chỗ để test đó thất bại, rồi trả lại.
Ghi vào báo cáo: test nào, đã phá chỗ nào, thông báo lỗi là gì. Nếu có test không thất
bại được dù đã phá code, hãy viết lại test đó.
