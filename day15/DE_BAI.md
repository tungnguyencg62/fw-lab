# Ngày 15: tự viết lại một worker hoàn chỉnh

Bài ôn cuối Giai đoạn 2. Ngày 12–14 bạn đã viết từng mảnh và xem kết quả chạy. Hôm nay ráp lại
thành **một worker chạy được**, tự viết, không nhìn lời giải. Kết quả cho biết bạn đã nắm Giai
đoạn 2 chưa, trước khi sang axum (Ngày 16).

## Luật

- Thời gian: **3 giờ 30 phút** gồm cả báo cáo. Ghi giờ bắt đầu và kết thúc vào `BAO_CAO.md`.
- **Không được mở**: `day14/reading/examples/story.rs`, `rust-backend-framework/crates/jobs/src/worker.rs`.
- **Được mở**: mọi code **bạn đã tự viết** ở Ngày 11–14 (`day12/worker`, `day13/pool`,
  `day14/reading`), tài liệu của tokio (https://docs.rs/tokio), compiler, rust-analyzer.
- Không dùng AI, kể cả autocomplete AI trong editor.
- Không `unwrap()`/`expect()` ngoài test, trừ chỗ có lý do rõ (như `try_acquire_owned` dưới đây).
- Không sửa `queue.rs`, `job.rs`, và phần test có sẵn. Được thêm test của bạn.
- Hết giờ thì dừng và nộp phần đã làm.

## Có gì trong `capstone/src/`

| File | Ai viết | Nội dung |
|---|---|---|
| `queue.rs` | có sẵn | "Database": `claim`, `mark_done`, `mark_failed`, `reap`, `release`. Mỗi hàm có chú thích đầu hàm |
| `job.rs` | có sẵn | Code của job giả (xong / treo / panic), `panic_message` |
| `guard.rs` | **bạn** | `AbortOnDrop` (có sẵn struct, thiếu phần `impl`) |
| `supervise.rs` | **bạn** | Task trông một job |
| `worker.rs` | **bạn** | `Worker::run`; `new` và `Config` có sẵn |

Mọi test chạy với `#[tokio::test(start_paused = true)]` (đồng hồ ảo): test dài "vài chục giây"
vẫn chạy xong trong tích tắc. Nếu worker làm sai khiến job không bao giờ xong, test thất bại
sau 120 giây ảo thay vì treo.

Đọc kỹ `queue.rs` (10 phút) trước khi viết: đó là "database" mà worker nói chuyện.

## Mảnh 1. `AbortOnDrop` (`guard.rs`), khoảng 10 phút

Cài trait để khi `AbortOnDrop` bị hủy thì task mà `AbortHandle` trỏ tới bị dừng.
Test: `cargo test guard`.

## Mảnh 2. `supervise` (`supervise.rs`), khoảng 50 phút

Hàm này chạy trong **một task riêng cho mỗi job**. Hành vi, theo thứ tự:

1. Chạy code của job trong một **task con**: `run_job(queue.clone(), worker.clone(), job)`.
2. Bảo đảm task con **bị dừng** nếu `supervise` kết thúc hoặc bị hủy giữa chừng, bằng `AbortOnDrop`.
   Chú ý: giá trị phải sống tới **cuối hàm**.
3. Chờ task con xong, tối đa `job_timeout`. Đổi kết quả thành `Ok(())` hoặc `Err(chuỗi lỗi)`:

   | Tình huống | Kết quả |
   |---|---|
   | Task con xong bình thường | `Ok(())` |
   | Task con panic | `Err("job panicked: {nội dung panic}")`, nội dung lấy bằng `panic_message` |
   | `JoinError` khác (task bị hủy) | `Err("job task was cancelled")` |
   | Hết giờ | `Err("timed out after {job_timeout:?}")`, ví dụ `timed out after 2s` |

4. Ghi kết quả xuống `queue`, với `id = job.id` và `attempt = job.attempts`:
   `Ok` → `mark_done`; `Err` → `mark_failed(..., &chuỗi lỗi)`. Giá trị trả về của chúng cho biết
   job còn thuộc worker này không; **hàm của bạn không cần làm gì thêm** với nó.
5. **Sau khi đã ghi xong**: trả vé (`drop(permit)`), rồi `finished.notify_one()`.

Mảnh này không có test riêng; test của `worker.rs` chạy nó.

## Mảnh 3. `Worker::run` (`worker.rs`), khoảng 90 phút

`run(self, shutdown, grace)` chạy tới khi `shutdown` bị hủy, rồi tắt êm. Hành vi:

**Chuẩn bị.** Vé = `Semaphore` với `config.concurrency` chỗ (`0` thì coi như `1`). Một `Notify`
để `supervise` báo "có job vừa xong". Một `JoinSet` giữ các task `supervise`.

**Vòng lặp**, chạy khi chưa bị hủy. Mỗi vòng:

1. Dọn các task `supervise` đã xong khỏi `JoinSet` (không chờ).
2. Nếu tới giờ reap: gọi `queue.reap()`. Lần đầu là ngay lúc bắt đầu; sau đó cứ mỗi
   `config.reap_every`.
3. Nếu còn vé trống: `queue.claim(&tên, số vé trống, config.lease)`. Mỗi job nhận về được **một vé**
   (`try_acquire_owned`: `claim` không bao giờ trả nhiều job hơn số vé trống, nên không thể hết vé;
   dùng `expect` với lý do rõ). Rồi tạo task `supervise` cho job đó, bỏ vào `JoinSet`.
4. **Chờ**, và trong **mọi** trường hợp chờ, lệnh tắt phải đánh thức worker:
   - Hết vé: chờ một job xong (`finished`), hoặc tới giờ reap, hoặc bị hủy.
   - Còn vé: chờ `config.poll` (không quá lúc phải reap), hoặc bị hủy.

**Tắt êm** (sau vòng lặp). Không claim thêm. Rồi:

1. Nếu còn task `supervise` đang chạy: chờ chúng xong, tối đa `grace`. Hết `grace` mà còn thì hủy
   hết (`JoinSet::shutdown`).
2. `queue.release(&tên)`: trả mọi job còn giữ về hàng đợi.
3. `run` chỉ trả về **sau** bước 2.

Điều phải đúng khi `run` trả về: không còn job nào của worker này ở trạng thái `Running`, và không
còn task job nào chạy ngầm.

## Công cụ cần dùng (đã học ở đâu)

| Cần | Học ở |
|---|---|
| `tokio::spawn`, `JoinHandle`, `JoinError::is_panic`, `abort_handle()` | Ngày 11, 13 |
| `JoinSet`: `spawn`, `try_join_next`, `join_next`, `shutdown`, `len` | Ngày 11, 14 |
| `Semaphore`: `available_permits`, `try_acquire_owned` | Ngày 13 |
| `tokio::time::timeout`, `sleep`, `Instant` | Ngày 11, 13 |
| `tokio::select!` (có hoặc không `biased;`) | Ngày 12 |
| `Notify`: `notify_one`, `notified().await` | `day14/DOC_HIEU.md` Câu 2 |
| `CancellationToken`: `is_cancelled`, `cancelled().await` | Ngày 13 |
| `impl Drop` | Ngày 14, Bài 2 |

## Thứ tự làm và lệnh chạy

```sh
cd /media/tungnguyen/DuLieu22/bt/rust/projects/download_git/rust-order-1-main/fw-lab/day15/capstone
cargo test guard                 # sau Mảnh 1
cargo test runs_every_job        # sau khi xong Mảnh 2 và phần cơ bản của Mảnh 3
cargo test                       # tất cả
```

Test hiển thị (9) là các kịch bản 1–8 của Ngày 14b viết thành câu lệnh kiểm tra. Khi một test
thất bại, đọc **tên test**: nó nói tình huống nào đang sai.

Gợi ý về thứ tự viết `worker.rs`: làm vòng lặp và `supervise` trước cho test
`runs_every_job_once...` qua (chưa cần tắt êm), rồi mới viết phần tắt êm.

## Sau khi làm xong

**1. Tự phá code (15 phút, không tính vào 3 giờ 30).** Phá **hai** chỗ trong code của bạn (không
sửa test), mỗi chỗ chạy `cargo test` và ghi test nào thất bại. Gợi ý: bỏ `drop(permit)`; đổi tên
biến `_abort` thành `_`; bỏ nhánh `shutdown.cancelled()` ở một chỗ chờ; bỏ `queue.release`.
Đây là bảng trong báo cáo.

**2. Sáu câu hỏi tổng kết Giai đoạn 2.** Trả lời trong `BAO_CAO.md`, không nhìn lại tài liệu:

1. `timeout` hết giờ thì task có bị dừng không? Cái gì dừng nó?
2. `let _abort = AbortOnDrop(..)` và `let _ = AbortOnDrop(..)` khác nhau thế nào?
3. `select!` không có `biased;` có thể gây lỗi gì? Cho một ví dụ.
4. Vì sao không được giữ `std::sync::MutexGuard` qua `.await`?
5. Worker bị `kill -9` giữa lúc chạy job: job ra sao, sau bao lâu thì chạy lại, vì sao?
6. Dù đã có `AbortOnDrop`, lease và timeout, vì sao job vẫn phải idempotent?

**3. Nộp.**

```sh
cargo fmt
cargo clippy --all-targets -- -D warnings
cargo test
cd ../.. && git add -A && git commit -m "Ngày 15: capstone worker" && git push
```

Rồi nhắn **"xong ngày 15"**. Tôi sẽ chạy thêm **10 test ẩn** trên code của bạn: các trường hợp
biên mà đề đã nêu rõ, đã được kiểm tra với một lời giải của tôi. **Đừng mở thư mục `.review/`**
ở gốc dự án trước khi nộp.
