# Ngày 7: báo cáo
Bắt đầu: hh:mm    Kết thúc: hh:mm

Rustlings xong traits, lifetimes, tests.

## Bài 1 (threads.rs)
- Bỏ `//` ở test `rc_cannot_cross_threads`: compiler báo gì? Vì sao `Arc` thì được:
Error: `Rc<i32>` cannot be sent between threads safely
within `{closure@src/threads.rs:177:23: 177:30}`, the trait `Send` is not implemented for `Rc<i32>`
threads.rs(177, 23): within this `{closure@src/threads.rs:177:23: 177:30}`
threads.rs(177, 9): required by a bound introduced by this call
threads.rs(177, 23): required because it's used within this closure
functions.rs(128, 8): required by a bound in `spawn`
vì Rc<i32> không cài đặt trait Send
- Bạn có quên `drop(tx)` lần nào không? Có
 Chuyện gì xảy ra:lỗi treo vĩnh viễn (deadlock) rx sẽ chờ mãi không bao giờ kết thúc

## Bài 2 (breaker.rs)
- Vì sao trạng thái `HalfOpen` chỉ cho **một** request đi thử, không phải tất cả: vì lúc đó chưa có gì chắc chắn dịch vụ đã thực sự sống lại

## Bài 3 (shared_breaker.rs)
- Tạm sửa `call` thành giữ khóa trong lúc chạy `op`: test nào thất bại? Nếu không có test đó, trên server chuyện gì xảy ra?
op_runs_without_the_lock_held test thất bại
toàn bộ server đi qua SharedBreaker sẽ bị xếp hàng chạy từng request một thay vì song song, mất khả năng từ chối nhanh khi dịch vụ sập, và có thể treo chết hoặc sập dây chuyền.

## So sánh với framework (làm sau cùng)
Mở `rust-backend-framework/crates/kernel/src/breaker.rs`. Ghi 2 điểm framework làm khác bạn, và đoán lý do:
1.
2.
Tôi chưa xem lại rust-backend-framework/crates/kernel/src/breaker.rs, nếu có thời gian tôi sẽ xem lại sau
bạn có thể lướt qua nếu được phép.
## Gợi ý đã dùng
-
