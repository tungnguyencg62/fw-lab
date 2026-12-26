# Hướng dẫn dùng `lab` và git

Tài liệu này trả lời ba câu hỏi: cài đặt một lần như thế nào, một ngày làm việc diễn ra ra sao, và khi có chuyện lạ thì làm gì.
Đọc hết một lần (khoảng 20 phút), sau đó chỉ cần quay lại mục 8 (bảng sự cố) khi kẹt.

## Mục lục

1. Ý tưởng: hai nơi, một công cụ
2. Cài đặt một lần
3. Một ngày làm việc
4. Từng lệnh của `lab`
5. `lab` làm gì với git phía sau
6. Chuyển ngày: vì sao code của bạn không bị ghi đè
7. Git cho người mới (và các tình huống thường gặp)
8. Bảng sự cố
9. Những điều không nên làm
10. Sao lưu và dùng máy khác

---

## 1. Ý tưởng: hai nơi, một công cụ

```text
  ~/.fw-course/                         fw-lab/   (git của bạn, đẩy lên GitHub)
  ─────────────                         ─────────────────────────────────────
  bản chuẩn của Claude:                 notes-api/      code của bạn (một dự án lớn dần từ Ngày 16)
    days/NN/skeleton   khung + todo!()  dayNN/DE_BAI.md      đề bài của ngày
    days/NN/solution   lời giải         dayNN/BAO_CAO.md     báo cáo của bạn
    days/NN/hidden     test ẩn          .lab/state           ngày hiện tại, đã qua kiểm tra chưa
    bin/lab            công cụ này      .lab/mine/           bản sao các file của bạn nếu bị thay
```

- Bạn **chỉ làm việc trong `fw-lab/`**. Thư mục `~/.fw-course/` là của Claude: có sẵn lời giải, nên **đừng mở nó trước khi nộp bài**
  (mở rồi thì mất giá trị của bài tập). Bạn không cần mở nó: mọi thứ cần xem đều do `lab` đưa ra, đúng lúc.
- `lab` là một script bash khoảng 400 dòng (`~/.fw-course/bin/lab`). Nó không có phép màu: gọi `cargo`, `git`, `diff`. Muốn biết một lệnh làm gì,
  đọc hàm `cmd_<tên>` trong file đó.
- Bạn không cần Claude để chạy lab. Claude chuẩn bị thêm ngày mới; khi hết ngày có sẵn, `lab next` sẽ báo.

Vòng lặp của mỗi ngày:

```text
lab next ──▶ đọc DE_BAI.md ──▶ viết code (thay todo!()) ──▶ lab check ──▶ (lặp cho tới khi qua)
                                                                   │
                                                                   ▼
              git push ◀── lab done ◀── điền BAO_CAO.md ◀── lab diff (so với bản chuẩn)
```

---

## 2. Cài đặt một lần

### 2.1 Kiểm tra công cụ

```sh
git --version      # cần có
cargo --version    # cần có (Rust)
bash --version     # cần có
```

### 2.2 Cho phép gõ `lab` ở bất kỳ đâu

```sh
mkdir -p ~/.local/bin
ln -s ~/.fw-course/bin/lab ~/.local/bin/lab
lab help
```

Nếu `lab help` báo "command not found": `~/.local/bin` chưa nằm trong `PATH`. Thêm dòng sau vào cuối `~/.bashrc`, rồi mở terminal mới:

```sh
export PATH="$HOME/.local/bin:$PATH"
```

### 2.3 Chỉ cho `lab` biết thư mục `fw-lab` của bạn

```sh
lab init /đường/dẫn/tới/fw-lab
```

`fw-lab` phải là một thư mục git (có `.git`). Lệnh này làm ba việc: ghi đường dẫn vào `~/.fw-course/config`; chép file hướng dẫn này vào `fw-lab/HUONG_DAN_LAB.md`
và **commit** nó (để cây git sạch, `lab next` mới chịu chạy); và cảnh báo nếu `.gitignore` chưa có `target/`.
Chỉ cần chạy **một lần** (chạy lại nếu bạn chuyển `fw-lab` sang chỗ khác).

Kiểm tra: `lab status` (lúc này nói "Chưa bắt đầu").

### 2.4 Đảm bảo `fw-lab/.gitignore` có `target/`

Mỗi lần `cargo build` sinh ra thư mục `target/` rất nặng (hàng trăm MB). `lab` dùng `git add -A`, nên nếu `target/` không bị bỏ qua thì nó bị commit.

```sh
cat fw-lab/.gitignore       # phải có dòng: target/
```

### 2.5 VS Code: để rust-analyzer thấy dự án `notes-api`

Trong `.vscode/settings.json`, mục `rust-analyzer.linkedProjects` phải có `"fw-lab/notes-api/Cargo.toml"`
(nhớ đường dẫn tính từ thư mục bạn mở trong VS Code). Sau khi sửa: `Ctrl+Shift+P`, chọn **rust-analyzer: Restart server**.
Dự án `notes-api` chỉ xuất hiện sau `lab next` lần đầu; nếu rust-analyzer không thấy nó thì restart lại.

### 2.6 Tắt gợi ý code bằng AI khi làm bài

Các bài tập có mục đích là **bạn** viết. Tắt autocomplete AI (Copilot, Kiro, Cursor...) trong thư mục `fw-lab`. rust-analyzer (gợi ý tên, kiểu) thì giữ.

---

## 3. Một ngày làm việc

Ví dụ với Ngày 17 (số ngày thay đổi, các bước giữ nguyên).

**Bước 1. Nhận đề.**

```sh
cd fw-lab
git status          # phải sạch. Nếu không: xem mục 7.
lab next
```

Bạn sẽ thấy ví dụ:

```text
▶ Chuẩn bị Ngày 17
  gộp   src/handlers.rs   (giữ phần bạn viết, thêm phần mới của ngày này)
  cập nhật: 3, thêm mới: 2, gộp: 1, giữ nguyên của bạn: 0, xóa: 0, thay do xung đột: 0
✓ Sẵn sàng. Đọc đề: fw-lab/day17/DE_BAI.md
```

**Bước 2. Đọc đề (`day17/DE_BAI.md`)** từ đầu đến cuối trước khi gõ code. Đề có: mục tiêu, thời gian dự kiến, bảng việc, thí nghiệm.

**Bước 3. Làm bài.** Trong `notes-api/`, tìm các chỗ cần viết:

- `todo!()`: hàm chưa có thân.
- Khối chú thích **VIỆC CẦN LÀM** ngay trên hàm: nói rõ phải làm gì, kèm gợi ý.
- Thứ tự gợi ý nằm ở đầu mỗi file và trong bảng ở `DE_BAI.md`.

Mẹo: đổi một hàm, chạy ngay test của nó (`cargo test <tên_test>`), rồi sang hàm khác. Đừng viết hết rồi mới chạy.

**Bước 4. Kiểm tra.**

```sh
lab check
```

Nó chạy ba lớp, **dừng ở lớp đầu tiên thất bại**:

1. **Test hiển thị** (`cargo test`): các test bạn thấy trong thư mục `tests/` và `#[cfg(test)]`.
2. **Test ẩn**: các trường hợp biên mà đề đã nói nhưng bạn không thấy test. Thất bại thì `lab` in tên test và thông báo; đọc lại mục "VIỆC CẦN LÀM" của đúng hàm đó.
3. **clippy** (`cargo clippy -- -D warnings`): mọi cảnh báo đều là lỗi.

Ngày đọc (như Ngày 23) không có test: `lab check` chạy một script kiểm tra báo cáo của bạn thay thế.

**Bước 5. So sánh với bản chuẩn.** Chỉ chạy được sau khi `lab check` qua.

```sh
lab diff              # liệt kê file khác bản chuẩn, và in phần khác
lab diff src/error.rs # chỉ một file
lab diff --code       # mở bằng trình so sánh của VS Code (dễ đọc hơn)
```

Dòng `-` là bản chuẩn, dòng `+` là của bạn. **Khác không có nghĩa là sai**: test là thước đo. Chỗ đáng đọc là nơi bản chuẩn viết gọn hơn,
an toàn hơn, hoặc xử lý một trường hợp mà bạn chưa nghĩ tới. Nếu thích bản chuẩn hơn ở một file: `lab take src/error.rs` (bản của bạn được sao lưu).

**Bước 6. Điền báo cáo** `day17/BAO_CAO.md`: giờ bắt đầu và kết thúc, các thí nghiệm, câu hỏi, phần tự phá code. Đây là chỗ học nhiều nhất.

**Bước 7. Chốt ngày.**

```sh
lab done
```

Nó chạy `cargo fmt`, chạy lại `lab check`, nhắc nếu báo cáo còn chỗ trống (`hh:mm`, `___`, ô bảng rỗng), rồi **commit** với thông điệp `Ngày 17: <tên bài>`.
Nó **không push**: bước cuối do bạn làm.

**Bước 8. Đẩy lên GitHub.**

```sh
git push
```

Hôm sau: `lab next`.

---

## 4. Từng lệnh của `lab`

| Lệnh | Việc làm | Khi nào dùng |
|---|---|---|
| `lab init DIR` | Ghi thư mục `fw-lab` vào cấu hình | Một lần |
| `lab status` | Ngày hiện tại, đã qua kiểm tra chưa, đã chốt chưa, git sạch hay bẩn, còn commit chưa push không | Bất cứ lúc nào, nhất là sáng ra |
| `lab next` | Nhận khung và đề của ngày kế tiếp | Đầu ngày; cần cây git **sạch** và ngày trước đã `lab done` |
| `lab check` | Test hiển thị, test ẩn, clippy | Liên tục khi làm |
| `lab diff [file] [--code] [--force]` | So sánh code của bạn với bản chuẩn | Sau khi `lab check` qua |
| `lab take FILE` | Lấy bản chuẩn của một file, sao lưu bản của bạn | Khi muốn dùng bản chuẩn ở một file |
| `lab reset FILE` | Đưa một file về khung ban đầu (có `todo!()`) | Khi muốn làm lại một file từ đầu |
| `lab done` | `fmt`, kiểm tra lại, commit | Cuối ngày |
| `lab help` | Danh sách lệnh | |

Chi tiết cần biết:

- **`lab next` từ chối chạy** nếu `git status` không sạch (có file chưa commit). Lý do: nó sẽ cập nhật nhiều file, và bạn cần một mốc để quay về.
  Nó cũng từ chối nếu ngày trước chưa `lab done`.
- **`lab diff` bị khóa** cho đến khi `lab check` qua. Lý do: xem lời giải sớm thì bài tập mất tác dụng. Thật sự kẹt thì hỏi Claude "gợi ý 1 <tên hàm>"
  (từ mềm đến cứng: 1 là hướng đi, 2 là cấu trúc, 3 gần như là code). `lab diff --force` mở khóa, nhưng hãy coi đó là bỏ cuộc.
- **`lab take` và `lab reset`** luôn sao lưu bản hiện tại vào `.lab/mine/dayNN/<file>` (đường dẫn tính từ trong `notes-api/`, ví dụ `.lab/mine/day17/src/handlers.rs`) (nếu đã có thì đánh số `~1~`, `~2~`...). Sau khi dùng, `lab check` bị đặt lại về "chưa qua".
- **`lab done`** sửa định dạng code bằng `cargo fmt` trước khi commit, nên đừng ngạc nhiên nếu file thay đổi vài dòng.
- Mọi lệnh đều chạy được từ bất kỳ thư mục nào (nó đọc cấu hình ở `~/.fw-course/config`).

---

## 5. `lab` làm gì với git phía sau

Mỗi ngày có **hai commit**:

```text
git log --oneline
  a1b2c3d Ngày 17: lỗi JSON thống nhất        ← lab done (code của bạn + báo cáo)
  9f8e7d6 Ngày 17: khung đề (lab next)        ← lab next (khung của ngày, trước khi bạn làm)
  5c4b3a2 Ngày 16: CRUD cơ bản                ← lab done của ngày trước
```

Nhờ vậy:

- `git diff HEAD~1` ngay sau `lab done` cho biết bạn đã viết những gì trong ngày (so với khung).
- Mỗi ngày là một mốc: sai thì quay về được (mục 7).

Hai thứ nằm trong `fw-lab/.lab/` và **được commit** (đừng xóa):

| Đường dẫn | Là gì |
|---|---|
| `.lab/state` | Ba dòng: `day=17`, `passed=0 hoặc 1`, `done=0 hoặc 1`. Nhờ nó `lab` biết bạn đang ở đâu, kể cả khi bạn sang máy khác |
| `.lab/mine/dayNN/` | Bản sao các file của bạn bị thay thế lúc chuyển ngày, hoặc do `lab take`/`lab reset` |

`lab` **không bao giờ**: `git push`, `git reset --hard`, `git clean`, xóa commit, hay sửa lịch sử. Mọi thứ nó làm đều quay lại được bằng git.

---

## 6. Chuyển ngày: vì sao code của bạn không bị ghi đè

Mỗi ngày, `notes-api` **lớn thêm**: Ngày 18 thêm file `validate.rs`, sửa `handlers.rs` và `models.rs`... Nhưng `handlers.rs` của bạn đã có code bạn viết ở Ngày 17.
Nếu `lab next` chép khung mới đè lên thì mất công của bạn. Nếu nó không đụng gì thì thiếu phần mới. Nên nó **gộp** (merge ba bên), từng file một:

So sánh ba thứ: bản chuẩn của Ngày N (lúc bạn bắt đầu), khung của Ngày N+1, và file hiện có của bạn.

| Tình huống của một file | `lab next` làm gì |
|---|---|
| Bạn **chưa sửa** (giống hệt bản chuẩn Ngày N) | Lấy khung mới |
| Bạn đã sửa, còn khung mới **không đổi** file này | Giữ file của bạn |
| Bạn đã sửa, khung mới **cũng đổi** file này, hai bên sửa **chỗ khác nhau** | Gộp tự động (`git merge-file`): giữ phần của bạn, thêm phần mới. In dòng xanh `gộp` |
| Hai bên sửa **cùng chỗ** (xung đột) | Lấy khung mới, và **cất bản của bạn** ở `.lab/mine/dayN/` |
| File chưa có ở bạn | Thêm mới |
| `Cargo.lock` | Luôn lấy theo khóa của khóa học (đảm bảo cùng phiên bản thư viện đã thử) |

Khi có xung đột, `lab next` in dòng vàng:

```text
  thay  src/handlers.rs   (xung đột với phần bạn sửa; bản của bạn: .lab/mine/day17/src/handlers.rs)
```

Ý nghĩa: hai cách viết quá khác nhau để gộp tự động. File hiện tại là khung mới của ngày; **bản cũ của bạn vẫn còn nguyên** ở hai chỗ:

```sh
# cách 1: file sao lưu
less .lab/mine/day17/src/handlers.rs
# cách 2: lấy từ git (commit "Ngày 17: ..." của lab done là HEAD~1, vì HEAD là commit "khung đề")
git show HEAD~1:notes-api/src/handlers.rs
```

Việc cần làm: so hai bản (`diff` hoặc `code --diff`), chép lại phần của bạn vào file mới ở chỗ phù hợp. Thường chỉ vài chục dòng. Đây là hiếm; phần lớn ngày không có xung đột.

---

## 7. Git cho người mới (và các tình huống thường gặp)

### 7.1 Bốn nơi code có thể nằm

```text
  sửa file ──▶ git add ──▶ git commit ──▶ git push
  (thư mục      (khu chờ     (lịch sử      (GitHub)
   làm việc)     "staged")    trên máy)
```

`lab done` làm hộ hai bước giữa (`add` và `commit`). Bước `push` là của bạn.

### 7.2 Lệnh hay dùng

| Lệnh | Làm gì |
|---|---|
| `git status` | Có file nào đã đổi, chưa commit? (xem đầu tiên mỗi sáng) |
| `git status -sb` | Bản ngắn, kèm nhánh và số commit chưa push |
| `git diff` | Xem **chi tiết** thay đổi chưa add |
| `git diff --stat` | Chỉ liệt kê file và số dòng đổi |
| `git log --oneline -10` | 10 commit gần nhất |
| `git add -A && git commit -m "..."` | Lưu mọi thay đổi thành một commit (khi muốn tự commit giữa ngày) |
| `git push` | Đẩy commit lên GitHub |
| `git pull` | Kéo commit mới từ GitHub về (khi làm từ máy khác) |
| `git show HEAD~1:đường/dẫn/file` | Xem nội dung một file ở commit trước |
| `git restore đường/dẫn/file` | **Vứt** thay đổi chưa commit của một file (quay về lần commit gần nhất). Không hỏi lại |
| `git restore --source=HEAD~1 đường/dẫn/file` | Lấy file ở commit trước về thư mục làm việc |

Thông điệp commit: `lab` đặt sẵn. Khi tự commit, viết câu ngắn nói đã làm gì ("Ngày 17: sửa get_one trả 404").

### 7.3 Tình huống

**(a) Sáng ra `lab next` báo "Cây git chưa sạch".**
Có file đổi mà chưa commit (thường là hôm qua quên `lab done`, hoặc bạn lỡ sửa gì đó). `git status` cho biết file nào.
- Nếu là việc của ngày trước: `lab done` rồi `lab next`.
- Nếu là thay đổi bạn không muốn: `git restore <file>`.
- Nếu muốn giữ tạm: `git add -A && git commit -m "WIP"`.

**(b) Tôi sửa hỏng một file, muốn quay lại lần commit gần nhất.**
`git restore notes-api/src/handlers.rs`. (Mất mọi thứ chưa commit trong file đó: chắc chắn rồi mới chạy.)

**(c) Tôi muốn làm lại một hàm từ đầu.**
`lab reset src/handlers.rs` đưa cả file về khung ban đầu của ngày (có sao lưu). Muốn chỉ một hàm thì tự xóa thân hàm và viết lại.

**(d) `git push` báo "rejected" / "non-fast-forward".**
GitHub có commit mà máy bạn chưa có (ví dụ bạn đã push từ máy khác). Chạy `git pull --rebase`, rồi `git push`. Nếu `pull` báo xung đột, dừng lại và hỏi Claude; đừng dùng `--force`.

**(e) `git push` hỏi mật khẩu rồi báo sai.**
GitHub không còn nhận mật khẩu tài khoản cho `git push` qua HTTPS. Dùng Personal Access Token thay mật khẩu, hoặc dùng SSH. Bạn đã push được các ngày trước, nên tình huống này chỉ xảy ra khi token hết hạn.

**(f) Tôi lỡ commit thư mục `target/` hoặc file bí mật (`.env`).**
Dừng, chưa push. Nói với Claude trước khi làm gì tiếp: gỡ file khỏi lịch sử cần lệnh cẩn thận. (Nếu đã push một **bí mật**, coi như bí mật đã lộ: đổi nó.)

**(g) `lab check` báo test thất bại, nhưng tôi chắc code đúng.**
Đừng sửa test. Chạy riêng test đó: `cd notes-api && cargo test <tên_test> -- --nocapture` rồi đọc thông báo. Test ẩn có cùng cách: `lab` in tên và thông báo; đọc "VIỆC CẦN LÀM" của hàm.

**(h) Tôi xem diff lỡ thấy lời giải trước khi tự làm xong.**
Không sao. Hãy xóa hàm đó đi và tự viết lại từ trí nhớ (`lab reset <file>`). Chép lại thì không học được gì, nhưng viết lại từ bản nhớ vẫn là luyện tập.

---

## 8. Bảng sự cố

| Triệu chứng | Nguyên nhân thường gặp | Cách xử lý |
|---|---|---|
| `lab: command not found` | `~/.local/bin` chưa trong `PATH`, hoặc chưa tạo symlink | Mục 2.2 |
| `Chưa cấu hình. Chạy: lab init ...` | Chưa `lab init`, hoặc file `~/.fw-course/config` bị xóa | `lab init /đường/dẫn/tới/fw-lab` |
| `... không phải thư mục git` | `lab init` trỏ nhầm thư mục | `lab init` lại với thư mục có `.git` |
| `Cây git chưa sạch` | Còn file chưa commit | 7.3 (a) |
| `Ngày N chưa chốt` khi `lab next` | Chưa chạy `lab done` | `lab check`, rồi `lab done` |
| `Chưa có ngày sau Ngày N` | Claude chưa chuẩn bị ngày tiếp | Nhắn Claude |
| `Chưa qua 'lab check'` khi `lab diff` | Cố ý: phải qua kiểm tra mới xem được | Làm tiếp, hoặc hỏi gợi ý |
| `Không biên dịch được` trong `lab check` | Lỗi cú pháp/kiểu; hoặc sửa chữ ký một hàm có sẵn | `cd notes-api && cargo build`, đọc lỗi từ **trên xuống**, sửa lỗi đầu tiên trước |
| Test ẩn "không chạy được (lỗi biên dịch)" | Bạn đổi chữ ký (tên, tham số, kiểu trả về) của hàm mà test ẩn gọi | Trả lại chữ ký như khung |
| Test treo rất lâu | Vòng lặp vô hạn, hoặc `.await` không bao giờ xong | Ctrl+C, rồi `cargo test <tên> -- --nocapture` để thấy dòng in cuối cùng |
| `clippy có cảnh báo` | Code đúng nhưng chưa gọn | Đọc gợi ý của clippy; thường nó nói rõ sửa thế nào |
| Lần build đầu rất chậm | Tải và biên dịch thư viện | Bình thường (vài phút). Những lần sau nhanh |
| `cannot find ... in offline mode` | Máy không có mạng và thư viện chưa tải | Nối mạng, chạy `cargo build` một lần |
| `lab next` in dòng vàng "thay ... xung đột" | Mục 6 | Lấy lại phần của bạn từ `.lab/mine/` |
| `port 3000 in use` khi `cargo run` | Một server cũ còn chạy | Ctrl+C ở terminal đó, hoặc `lsof -i :3000` rồi `kill <pid>` |
| rust-analyzer không thấy `notes-api` | Chưa vào `linkedProjects`, hoặc chưa restart | 2.5 |

---

## 9. Những điều không nên làm

- **Không sửa file test** (`tests/*.rs`, `#[cfg(test)]` có sẵn) để cho qua. Test là đề bài. `lab next` sẽ ghi đè lên chúng ở ngày sau.
- **Không xóa `.lab/`**. `lab` mất trí nhớ về ngày hiện tại.
- **Không sửa `.lab/state` bằng tay** để "qua" ngày. Nó chỉ lừa được chính bạn.
- **Không mở `~/.fw-course/days/*/solution`** trước khi `lab check` qua.
- **Không `git push --force`**. Không `git reset --hard` khi chưa chắc.
- **Không commit** `target/`, `.env`, file chứa mật khẩu.
- **Không chạy `lab next` khi còn nửa chừng**: ngày cũ chưa `lab done` thì nó từ chối, đó là điều tốt.
- **Không sửa tay `Cargo.lock`** hoặc phiên bản thư viện trong `Cargo.toml` để "nâng cấp". Phiên bản đã được khóa để mọi bài chạy giống nhau.

---

## 10. Sao lưu và dùng máy khác

**Code của bạn** (`fw-lab`) đã nằm trên GitHub sau mỗi `git push`.

**Làm trên máy khác:**

```sh
git clone https://github.com/<bạn>/fw-lab.git
# máy mới cần cùng bộ công cụ: ~/.fw-course (xem dưới)
ln -s ~/.fw-course/bin/lab ~/.local/bin/lab
lab init /đường/dẫn/tới/fw-lab
lab status          # đọc ngày hiện tại từ .lab/state (đã nằm trong git)
```

**Thư mục `~/.fw-course/`** (bản chuẩn, test ẩn, công cụ) là kho git riêng, **chưa có remote**. Nếu máy hỏng mà không có nó, bạn vẫn giữ toàn bộ code, nhưng không còn `lab`
và các ngày chưa làm. Nên tạo một repo **private** trên GitHub và đẩy lên (private: trong đó có lời giải):

```sh
cd ~/.fw-course
git remote add origin git@github.com:<bạn>/fw-course-private.git   # repo private, tạo trống trên GitHub
git push -u origin main                                             # (nhánh có thể tên master: xem `git branch`)
```

Mỗi khi Claude thêm ngày mới, `cd ~/.fw-course && git add -A && git commit -m "..." && git push`.

---

## Phụ lục: một phiên làm việc mẫu

```text
$ cd fw-lab
$ lab status
Ngày 17: lỗi JSON thống nhất
  qua lab check : có
  đã chốt (done): có
  ngày kế tiếp  : 18
  git           : sạch
$ git push                       # nếu lab status nhắc còn commit chưa push
$ lab next
▶ Chuẩn bị Ngày 18
...
✓ Sẵn sàng. Đọc đề: fw-lab/day18/DE_BAI.md
$ code day18/DE_BAI.md           # đọc đề
  ... làm bài, cargo test từng hàm ...
$ lab check
✗ Test hiển thị: 31 qua, 3 thất bại
    ✗ a_blank_title_is_a_422
    ...
  ... sửa ...
$ lab check
✓ Test hiển thị: 39 qua
✓ Test ẩn: 9 qua
✓ clippy sạch
✓ Ngày 18 qua. Tiếp theo: lab diff ..., rồi lab done.
$ lab diff
$ code day18/BAO_CAO.md          # điền báo cáo
$ lab done
✓ Đã commit: Ngày 18: validation: ValidatedJson và lỗi 422
$ git push
```
