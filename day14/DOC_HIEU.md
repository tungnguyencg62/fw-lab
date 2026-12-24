# Ngày 14: đọc `worker.rs` của framework

File: `rust-backend-framework/crates/jobs/src/worker.rs` (336 dòng). Mở nó trong editor, cạnh
file này. Bạn đã tự viết gần đủ mọi mảnh của nó ở Ngày 12 và 13; hôm nay nối các mảnh lại.

**Thứ tự trong ngày:**

1. Làm 3 bài code trong `day14/reading` (khoảng 60 phút). **Chưa mở `worker.rs`.**
2. Đọc `worker.rs` theo 5 bước dưới (khoảng 90 phút), trả lời câu hỏi vào `BAO_CAO.md`.
3. So 3 bài của bạn với bản trong `worker.rs` (cuối file đó: `error_backoff`, `AbortOnDrop`,
   `panic_message`).

Khác biệt lớn duy nhất so với Ngày 12–13: hàng đợi không phải channel mà là **bảng Postgres**
`fw.jobs`. "Lấy job" là một câu SQL (`store::claim`), "trả job lại" là một câu SQL khác
(`store::release`). Phần SQL học ở Ngày 44; hôm nay coi chúng như hàm có sẵn.

## Bước 1. Đọc chú thích đầu file (dòng 1–17)

Đây là bản tóm tắt cả file. Đọc chậm, mỗi dòng ứng với một đoạn code bên dưới.

**Câu 1.** Ghép mỗi dòng của chú thích với thứ bạn đã viết:

| Dòng trong chú thích | Bạn đã viết ở đâu |
|---|---|
| `claim as many jobs as there are free slots` | |
| `no slot free → wait until a job finishes` | |
| `on shutdown: stop claiming` | |
| `wait for running jobs up to the grace period` | |
| `cancel the rest and give them back` | |
| `Each job runs in its own task under tokio::time::timeout` | |
| `a panic is caught` | |

## Bước 2. `Worker::run`, phần chuẩn bị (dòng 64–85)

- `Semaphore::new(self.config.concurrency)`: giống `slots` của bạn ở `pool.rs`.
- `Notify`: mới. Một "chuông" mà task này rung (`notify_one`), task kia chờ (`notified().await`).

**Câu 2.** `finished` (kiểu `Notify`) được rung ở đâu (tìm `notify_one`) và được chờ ở đâu
(tìm `notified`)? Nó thay cho việc gì mà `pool.rs` của bạn làm bằng `acquire_owned().await`?

## Bước 3. Vòng lặp chính (dòng 87–155)

Đọc từng khối, theo thứ tự:

| Dòng | Khối | Ghi chú |
|---|---|---|
| 88–94 | `try_join_next` | Dọn các task đã xong khỏi `JoinSet` (không chờ) |
| 96–99 | `reap` mỗi 15 giây | Tìm job mà worker giữ nó đã chết (xem Câu 5) |
| 101–135 | `claim` | Hỏi database tối đa `free` job; mỗi job một task `supervise` |
| 112–114 | `try_acquire_owned` | Lấy vé **không chờ** |
| 125–135 | lỗi khi `claim` | `error_backoff`: Bài 1 của bạn |
| 139–155 | chờ | Ba trường hợp chờ, mỗi trường hợp một `select!` |

**Câu 3.** Ở `pool.rs` bạn lấy vé bằng `acquire_owned().await` (có chờ). Ở đây là
`try_acquire_owned()` (không chờ, hết vé thì bỏ qua job). Vì sao ở đây không cần chờ?
(Gợi ý: `claim` được gọi với số lượng bằng bao nhiêu?)

**Câu 4.** Mọi `select!` trong vòng lặp đều có nhánh `shutdown.cancelled()`. Nếu quên nhánh đó
ở `sleep(poll_interval)`, worker tắt chậm thêm tối đa bao lâu? Còn quên ở `sleep(delay)` của
nhánh lỗi thì sao (nhớ `MAX_ERROR_BACKOFF`)?

## Bước 4. `reap` và `drain` (dòng 160–196)

**Câu 5.** `drain` chạy khi tắt êm. Nhưng nếu tiến trình bị **giết** (`kill -9`, server mất
điện, Docker gửi SIGKILL sau `stop_grace_period`), `drain` không bao giờ chạy. Job đang chạy dở
khi đó được cứu bằng cách nào? (Đọc `reap`, và chữ `lease` trong chú thích đầu file.)

**Câu 6.** `tasks.shutdown().await` hủy các task `supervise`. Theo Bài 2 của bạn, nếu
`supervise` không có `AbortOnDrop`, chuyện gì xảy ra với job đang chạy bên trong?

## Bước 5. `supervise` và `record` (dòng 213–312)

So `supervise` với `run_isolated` của bạn (Ngày 13):

| Framework | Bạn |
|---|---|
| `tokio::spawn(handler.call(...))` | `tokio::spawn(run_job(...))` |
| `timeout(handler.timeout(), run)` | `timeout(limit, &mut handle)` |
| `Ok(Err(e)) if e.is_panic()` → `JobError::retry("job panicked: ...")` | `Outcome::Panicked` |
| `Err(_)` → `JobError::retry("timed out ...")` | `handle.abort(); Outcome::TimedOut` |
| `AbortOnDrop(run.abort_handle())` | (không có) |

**Câu 7.** Bạn gọi `handle.abort()` trong nhánh hết giờ. Framework không gọi `abort()` ở nhánh
đó. Task chạy job vẫn bị dừng khi hết giờ: nhờ dòng nào?

**Câu 8.** `drop(permit)` nằm **sau** `record(...)`, tức là sau khi đã ghi kết quả xuống
database. Nếu trả vé ngay khi job xong (trước `record`), tối đa có bao nhiêu kết nối database
dùng cùng lúc? (Gợi ý: worker lấy job mới ngay khi có vé, trong lúc các task cũ còn đang ghi.)

**Câu 9.** `record` có trường hợp `Ok(false) => "job finished after its lease was taken over"`.
Kể một tình huống dẫn tới dòng log này. (Gợi ý: Câu 5, với một job chạy rất chậm.)

## Sau khi đọc

Ghi vào báo cáo **một** điều framework làm mà bạn thấy hợp lý nhất, và **một** chỗ bạn
vẫn chưa hiểu. Chỗ chưa hiểu là thứ tôi sẽ giải thích ở lần review.
