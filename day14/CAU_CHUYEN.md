# Ngày 14b: xem worker chạy thật, qua 8 kịch bản

`worker.rs` dài vì nó xử lý nhiều tình huống cùng lúc. Cách dễ nhất để hiểu là **xem từng tình
huống một**. File `day14/reading/examples/story.rs` là một worker thu nhỏ có cùng cấu trúc với
`worker.rs`, nhưng "database" là một bảng trong bộ nhớ và thời gian là thời gian ảo. Mỗi kịch
bản chạy xong trong tích tắc và in ra một dòng thời gian: ai làm gì, lúc nào.

```sh
cd /media/tungnguyen/DuLieu22/bt/rust/projects/download_git/rust-order-1-main/fw-lab/day14/reading
cargo run --example story              # liệt kê kịch bản
cargo run --example story -- 1         # chạy kịch bản 1
cargo run --example story -- all > ../story.txt   # lưu tất cả để đọc từ từ
```

Chương trình dùng lại hai mảnh bạn đã viết: `AbortOnDrop` và `panic_message`. Kịch bản 6 chạy
đúng thứ bạn thử ở Bài 2 (bỏ `AbortOnDrop`), nên là kịch bản đáng xem nhất.

## 1. Cách đọc một dòng

```
[ 3.50s]     job #2@B         bắt đầu (worker B, lần 1)
   │          │       │
   │          │       └─ worker nào chạy nó (A hay B)
   │          └─ ai đang nói; thụt vào càng sâu thì càng "con"
   └─ thời gian ảo kể từ lúc kịch bản bắt đầu
```

Ba tầng task, mỗi tầng thụt vào hai khoảng trắng:

```
worker A  (một task, chạy vòng lặp chính: Worker::run)
 ├── supervise #1@A  (một task cho MỖI job; JoinSet `tasks` của worker giữ nó)
 │     └── job #1@A  (task chạy code của job; supervise tạo bằng tokio::spawn)
 └── supervise #2@A
       └── job #2@A
```

Vì sao hai tầng (supervise và job) mà không phải một? Vì supervise cần đứng **ngoài** để
đặt giới hạn thời gian (`timeout`) và bắt panic của job, rồi **ghi kết quả** xuống database.
Nếu job chạy thẳng trong task của supervise thì job panic làm supervise chết theo, và
kết quả không bao giờ được ghi.

Các ký hiệu: `✉` là "tác dụng thật" (job chạy tới cuối: gửi email, trừ tiền...), `🛑` là task bị
abort giữa chừng, `⏳ ✅ ☠ 🏃` là trạng thái một dòng trong database.

## 2. Tám kịch bản

Với mỗi kịch bản, **đoán trước** (viết ra giấy 2 dòng), rồi mới chạy. Đoán sai ở đâu là chỗ
bạn học được nhiều nhất.

| # | Kịch bản | Câu hỏi để đoán trước | Nối với `DOC_HIEU.md` |
|---|---|---|---|
| 1 | Bình thường: 5 job, 2 job cùng lúc | Job #3 bắt đầu lúc nào? Vì sao ngay lúc đó mà không chờ 0,5 giây? | Câu 2, 3 |
| 2 | Một job treo | Job #1 treo 2 giây: job #3 có phải chờ nó không? Tổng thời gian bao nhiêu? | Câu 7 |
| 3 | Job panic | Worker có chết không? Lý do panic đến từ đâu? | Bài 3 `panic_message` |
| 4 | Tắt êm, kịp xong | #4, #5 sau khi worker A dừng ở trạng thái gì? Ai làm chúng? | `drain` |
| 5 | Hết ân hạn, **có** `AbortOnDrop` | Job #2 bị dừng bởi dòng nào? Tác dụng thật xảy ra mấy lần? | Câu 6, 7 |
| 6 | Hết ân hạn, **không có** `AbortOnDrop` | Tác dụng thật xảy ra mấy lần? Vì sao? | Câu 6 |
| 7 | Worker chết đột ngột (`kill -9`) | Ai cứu hai job? Sau bao lâu? Cần `release` không? | Câu 5 |
| 8 | Lease bị lấy | Vì sao `mark_done` thất bại mà job vẫn chạy 2 lần? | Câu 9 |

### Điều cần thấy ở từng kịch bản

**Kịch bản 1: vé (semaphore) là trung tâm.** Dòng `vé còn lại 0/2` nghĩa là worker không claim
thêm nữa. Lúc 1,00s hai job xong, trả vé, rung chuông `finished.notify_one()` → worker thức dậy
và claim #3, #4 **ngay lập tức**, không đợi chu kỳ hỏi database 500 ms. Đây là lý do `worker.rs`
có `Notify` (Câu 2).

**Kịch bản 2: job treo chỉ chiếm một vé.** Từ 0s tới 2s, job #1 giữ một vé; vé còn lại làm xong
#2 (1s) rồi #3 (2s). Lúc 2,00s thấy hai dòng liền nhau: supervise ghi "timed out", rồi
`_abort` bị hủy và job #1 hiện `🛑 task bị abort`. Đó là lần đầu bạn thấy `AbortOnDrop` làm việc:
hết giờ thì `timeout` chỉ ngừng *chờ*, còn task treo vẫn sống, và chính `AbortOnDrop` mới dừng
nó (Câu 7).

**Kịch bản 3: panic không lan ra.** Hai dòng `job panicked: hết hàng` và `job panicked: sản
phẩm 3 lỗi` cho thấy `panic_message` đọc được cả hai kiểu panic (`&str` và `String`). Job #2
chạy xong bình thường trong lúc #1, #3 panic. Worker không chết. Cuối cùng #1 và #3 hết lần
thử nên `☠ chết`.

**Kịch bản 4: tắt êm.** Nhìn `[ 1.50s] 🔔` rồi `ngừng claim job mới`. Job #2, #3 đang chạy được
làm tới 2,00s. #4 và #5 chưa ai lấy nên vẫn `⏳ chờ`, và worker B của bản mới nhặt chúng lên.
Không có gì bị mất, và không có gì chạy hai lần.

**Kịch bản 5: dừng thật sự.** Đây là điểm mấu chốt, đọc chậm. Thứ tự các dòng lúc 3,50s:

```
worker A  ⏰ hết ân hạn → tasks.shutdown(): hủy các task supervise
job #2@A  🛑 task bị abort giữa chừng
worker A  release: trả 1 job chưa xong về hàng đợi
```

Chuỗi nhân quả: `tasks.shutdown()` hủy task `supervise #2` → các biến của `supervise` bị
hủy (drop), trong đó có `_abort` → `Drop` của `AbortOnDrop` chạy → `abort()` → task job bị dừng.
Chỉ khi job đã dừng thật thì `release` trả job về hàng đợi mới an toàn.

**Kịch bản 6: cái giá của việc quên `AbortOnDrop`.** Cùng đề với kịch bản 5. Lần này **không có
dòng `🛑`**. Job #2 của worker A vẫn chạy ngầm, "không ai trông", trong khi worker A đã báo
cho database "job này trả lại rồi" và worker B nhận nó. Kết quả:

```
[ 6.00s] job #2   ✉ chạy tới cuối      ← task "ma" của A xong (A đã dừng từ 3,50s)
[ 9.50s] job #2   ✉ chạy tới cuối      ← worker B chạy lại từ đầu
✉ job #2: 2 LẦN (worker A, B) ✘ gửi email 2 lần, trừ tiền 2 lần
```

Không có lỗi biên dịch, không có dòng log đỏ, test thông thường không bắt được. Chỉ có người dùng
nhận hai email. Đó là lý do Bài 2 của bạn có test `cancelling_the_supervisor_stops_the_job`.

**Kịch bản 7: `kill -9`.** Worker A bị giết lúc 1,00s. Không `drain`, không `release`: không dòng
code nào của A chạy được nữa. Database vẫn ghi `🏃 đang chạy (A)` (xem dòng `📋 DB` lúc 1,20s). Lúc
3,20s, B `reap`, thấy lease của A đã quá hạn (3 giây), trả hai job về hàng đợi và chạy. Hai job
cuối cùng có tác dụng thật **đúng 1 lần**, vì job của A chưa kịp xong khi A chết. Đó là Câu 5.
Độ trễ 3 giây là cái giá của việc không biết A chết hay chỉ chậm: lease là "bao lâu thì dám
tin là A đã chết".

**Kịch bản 8: lease bị lấy.** Câu trả lời Câu 9 của bạn chính là kịch bản này, và bạn đã tả đúng:
B lấy job #1 lúc 2,10s; lúc 5,00s A xong, `mark_done` không còn khớp (`locked_by` giờ là B),
dòng `KẾT QUẢ BỊ BỎ`. Nhưng lưu ý hai điều. Một: tác dụng thật của A **đã xảy ra rồi** lúc 5,00s,
bị bỏ chỉ là dòng ghi database. Hai: kết quả cuối vẫn là hai lần gửi email. Framework không thể
ngăn chuyện này một cách tuyệt đối (A không biết mình đã mất lease); nó chỉ giảm khả năng bằng
`lease = timeout + 30 giây`, và đẩy phần còn lại cho **người viết job**: job phải *idempotent*,
chạy hai lần cũng không gây hại (ví dụ: ghi "đã gửi email cho đơn #123" vào database, kiểm
tra trước khi gửi). Ngày 46 sẽ viết một job như vậy.

## 3. Sáu thí nghiệm (sửa số trong `story.rs`, đoán trước rồi chạy)

Mỗi thí nghiệm sửa **một** con số. Ghi dự đoán vào báo cáo trước khi chạy.

| # | Sửa gì | Câu hỏi |
|---|---|---|
| E1 | Kịch bản 1: trong `s1_normal`, `Worker::new("A", &db)` rồi đặt `w.concurrency = 1` (làm theo mẫu `s2_hang`) | Tổng thời gian bao nhiêu giây? Còn nếu `concurrency = 5`? |
Nếu đặt w.concurrency = 1
Tổng thời gian sẽ là: 6 giây.
Nếu đặt w.concurrency = 5
Tổng thời gian sẽ là: 2 giây.

| E2 | Kịch bản 4: `deploy_story(..., ms(1500), secs(3), ...)` đổi `ms(1500)` thành `ms(500)` | Lúc đó job nào đang chạy? #4, #5 thành ra sao? |
0.00s: Worker A khởi động, lấy 2 vé, claim Job #1 (cần 1s) và Job #2 (cần 2s). Cả hai bắt đầu chạy.
0.50s:
Job #1 đã chạy được 0.5s (còn 0.5s nữa mới xong).
Job #2 đã chạy được 0.5s (còn 1.5s nữa mới xong).
QUAN TRỌNG: Vì cả 2 vé đều đang bị chiếm, Worker A chưa thể và chưa claim bất kỳ job nào khác.
👉 Trả lời câu hỏi 1: Tại thời điểm 500ms, chỉ có Job #1 và Job #2 đang chạy. Job #3, #4, #5 vẫn đang nằm nguyên trong Database ở trạng thái chờ
Job #3, #4, #5 sẽ KHÔNG BAO GIỜ được Worker A chạm vào
Job #3, #4, #5 sẽ được chạy trong Worker B

| E3 | Kịch bản 5: đổi `secs(2)` (ân hạn) thành `secs(6)` | Còn dòng `🛑` không? Job #2 chạy xong ở worker nào? |
không Còn dòng `🛑` 
Job #2 chạy xong ở worker A

| E4 | Kịch bản 7: `a.lease = secs(3)` và `b.lease = secs(3)` đổi thành `secs(10)` | B reap job của A lúc mấy giờ? Vậy lease dài hơn thì lợi và hại gì? |
B reap job của A lúc ~10.20s
Việc chọn độ dài lease là một sự đánh đổi (trade-off). Không có con số nào là hoàn hảo, nó phụ thuộc vào đặc thù của job

| E5 | Kịch bản 2: đổi `w.job_timeout = secs(2)` thành `secs(0)` rồi `secs(10)` (hai lần chạy) | Job nào thành công, job nào chết, trong từng trường hợp? |
secs(0) không job nào thành công
secs(10) trạng thái cuối: #1 ☠  chết [đã thử 2] | #2 ✅ xong [đã thử 1] | #3 ✅ xong [đã thử 1]


| E6 | Trong `s2_hang`: đổi `(1, Behavior::Hangs)` thành `(1, Behavior::Works(5000))`, rồi thêm `w.guard = false;` ngay dưới dòng `w.job_timeout = secs(2);`. Chạy, rồi chạy lại với `w.guard = true;` | Job #1 cần 5 giây nhưng timeout 2 giây. Database ghi gì về job #1? Có dòng `✉` cho job #1 không, ở trường hợp nào? |
[ 5.00s]     job #1@A         ✉ chạy tới cuối: TÁC DỤNG THẬT xảy ra (gửi email, trừ tiền...)
📋 DB                 trạng thái cuối: #1 ☠  chết [đã thử 2] | #2 ✅ xong [đã thử 1] | #3 ✅ xong [đã thử 1]

Kết quả của E6 (đoán xong mới đọc): ở cả hai trường hợp, database ghi job #1 là `☠ chết` vì hai
lần đều bị "timed out". Nhưng khi `guard = false`, lúc 5,00s vẫn hiện `✉ chạy tới cuối` cho job
#1: task của lần thử đầu bị `timeout` bỏ rơi chứ không bị dừng, nó chạy ngầm tới hết 5 giây và
thực hiện tác dụng thật (gửi email) dù database đã coi job là thất bại. Khi `guard = true` thì không
có dòng `✉` nào cho job #1. (Kịch bản dừng lúc 5,01s nên bạn chỉ thấy một lần; task ngầm của
lần thử thứ hai sẽ còn gửi thêm một email nữa lúc 8s.)

## 4. Quay lại `worker.rs`

Sau khi xem xong, mở lại `worker.rs` và tìm các dòng sau. Mỗi dòng bạn đã thấy chạy trong một
kịch bản:

| Dòng trong `worker.rs` | Kịch bản đã thấy nó chạy |
|---|---|
| `let slots = Arc::new(Semaphore::new(...))` (81) | 1 (`vé còn lại`) |
| `finished.notified()` (145) và `finished.notify_one()` | 1 (job #3 bắt đầu ngay lúc 1,00s) |
| `self.reap().await` (96–99) | 7, 8 |
| `while !shutdown.is_cancelled()` (87) | 4 (`ngừng claim job mới`) |
| `self.drain(tasks, grace)` (157) → `timeout(grace, all_done)` | 4 (kịp), 5 (hết hạn) |
| `tasks.shutdown().await` (186) | 5, 6 |
| `store::release` (189) | 4, 5, 6 |
| `tokio::spawn(handler.call(...))` trong `supervise` (233) | tầng thứ ba, mọi kịch bản |
| `let _abort = AbortOnDrop(run.abort_handle())` (238) | 2, 5 (có), 6 (không có) |
| `timeout(handler.timeout(), run)` (240) | 2 |
| `panic_message(e.into_panic())` (244) | 3 |
| `Ok(false) => "job finished after its lease was taken over"` (286, trong `record`) | 8 |

## 5. Tự kiểm tra

Trả lời được 4 câu này không nhìn lại là bạn đã hiểu `worker.rs`:

1. Job treo 10 phút thì worker làm gì, và nó có ảnh hưởng tới job khác không?
Job có job_timeout,Khi job chạy quá job_timeout supervise sẽ hết hạn
không ảnh hưởng tới job khác


2. Deploy bản mới lúc có 3 job đang chạy, mỗi job còn 1 giây: chuyện gì xảy ra? Còn nếu mỗi job còn
   1 giờ?
Cả 3 job hoàn thành bình thường, không bị gián đoạn
Mỗi job còn 1 giờ: 3 job bị hủy giữa chừng,3 job được trả về hàng đợi

3. Server bị mất điện lúc đang chạy 5 job: sau đó các job đó ra sao, và sau bao lâu?
5 job vẫn nằm trong Database ở trạng thái Running
Thời gian tối đa: lease + REAP_INTERVAL 

4. Vì sao job của framework phải *idempotent*, dù đã có `AbortOnDrop`, lease và timeout?
Vấn đề: Worker KHÔNG chết, nhưng bị "đóng băng"