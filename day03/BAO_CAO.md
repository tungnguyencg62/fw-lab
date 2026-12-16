# Ngày 3: báo cáo
Bắt đầu: hh:mm    Kết thúc: hh:mm

## Rustlings (move_semantics)
- Làm được tới bài: 06_move_semantics
- Bài khó nhất, vì sao:

## Bài 1, Bài 2
- Hai dòng thử bỏ `//` (basics: `notes.len()`, cart: `cart.add`): compiler báo lỗi gì, vì sao:
  - basics: vì biến notes đã chuyển quyền sở hửu vào trong hàm into_titles
  - cart: khi cart.checkout() thì quyền sở hửu thuộc về  checkout, nên cart.add phía sau báo lỗi
- Đã dùng gợi ý nào (ví dụ "gợi ý 1 longest_title"):

## Bài 3 (fix_me.rs)
| Lỗi | Mã lỗi | Compiler nói gì (bằng lời của bạn) | Đã sửa thế nào |
|---|---|---|---|
| 1 greet_all | | | |
| 2 push_double_max | | | |
| 3 shout | | | |
| 4 swap_ends | | | |

## Bài 4
- Test của bạn có thất bại được không? Tạm sửa sai `take` (ví dụ chỉ trả về mà không xóa khỏi giỏ), chạy test của bạn: nó có báo lỗi không?
