//! Câu chuyện chạy được của `crates/jobs/src/worker.rs`.
//!
//! Đây là một worker thu nhỏ có **cùng cấu trúc** với worker của framework, nhưng "database"
//! là một bảng trong bộ nhớ (không cần Postgres) và mọi thời gian là **thời gian ảo**: chương
//! trình chạy xong trong tích tắc nhưng mốc `[ 1.50s]` vẫn đúng như đã trôi qua 1,5 giây.
//! Kịch bản nào cũng in ra một "dòng thời gian": ai làm gì, lúc nào.
//!
//! Chạy:
//!   cargo run --example story              # liệt kê các kịch bản
//!   cargo run --example story -- 1         # chạy kịch bản số 1
//!   cargo run --example story -- all       # chạy cả 8 kịch bản
//!
//! Hướng dẫn đọc kết quả và câu hỏi cho từng kịch bản: `fw-lab/day14/CAU_CHUYEN.md`.
//!
//! Đối chiếu với `worker.rs` của framework:
//!   Worker::run   ↔ `worker.rs` dòng 64–157   (vòng lặp chính, drain)
//!   drain         ↔ dòng 172–196
//!   supervise     ↔ dòng 213–269
//!   Db::claim / mark_done / mark_failed / reap / release ↔ `store.rs` (SQL thật)
//!
//! Dùng lại hai mảnh bạn đã viết: `AbortOnDrop` và `panic_message`.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use reading::abort_on_drop::AbortOnDrop;
use reading::panic_message::panic_message;
use tokio::sync::{Notify, OwnedSemaphorePermit, Semaphore};
use tokio::task::{JoinHandle, JoinSet};
use tokio::time::{Instant, sleep, timeout};
use tokio_util::sync::CancellationToken;

// ---------------------------------------------------------------------------------------------
// In dòng thời gian
// ---------------------------------------------------------------------------------------------

static START: Mutex<Option<Instant>> = Mutex::new(None);

/// In một dòng: mốc thời gian, rồi `who` thụt vào theo `indent` (worker 0, supervise 1, job 2).
fn say(indent: usize, who: &str, msg: &str) {
    let t = START
        .lock()
        .unwrap()
        .map_or(0.0, |s| s.elapsed().as_secs_f64());
    let who = format!("{}{}", "  ".repeat(indent), who);
    println!("[{t:>5.2}s] {who:<20} {msg}");
}

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

fn secs(n: u64) -> Duration {
    Duration::from_secs(n)
}

// ---------------------------------------------------------------------------------------------
// "Database": bảng jobs trong bộ nhớ
// ---------------------------------------------------------------------------------------------

/// Job làm gì khi chạy. Chỉ để dựng kịch bản.
#[derive(Clone, Copy)]
enum Behavior {
    /// Chạy `ms` mili giây rồi xong.
    Works(u64),
    /// Chờ mãi một dịch vụ không trả lời.
    Hangs,
    /// Panic sau `ms` mili giây.
    Panics(u64),
}

#[derive(Clone)]
enum Status {
    /// Chờ được lấy; chưa tới `run_at` thì chưa ai được lấy.
    Pending {
        run_at: Instant,
    },
    /// Một worker đang giữ job tới `lease_until`. Quá hạn mà chưa xong thì worker khác lấy lại.
    Running {
        worker: String,
        lease_until: Instant,
    },
    Done,
    Dead,
}

#[derive(Clone)]
struct Row {
    id: u64,
    behavior: Behavior,
    status: Status,
    attempts: u32,
    max_attempts: u32,
}

enum Failed {
    /// Sẽ thử lại sau khoảng này.
    Retrying(Duration),
    /// Hết số lần thử.
    Dead,
    /// Job không còn thuộc worker này nữa (lease đã bị lấy).
    Stale,
}

/// Thời gian chờ trước khi thử lại một job lỗi.
const RETRY_DELAY: Duration = Duration::from_secs(1);

struct Db {
    rows: Mutex<BTreeMap<u64, Row>>,
    /// "Tác dụng thật" của job (gửi email, trừ tiền...): ghi mỗi khi một job **chạy tới cuối**.
    effects: Mutex<Vec<(u64, String)>>,
}

impl Db {
    fn new(jobs: Vec<(u64, Behavior)>, max_attempts: u32) -> Arc<Self> {
        let now = Instant::now();
        let rows = jobs
            .into_iter()
            .map(|(id, behavior)| {
                let row = Row {
                    id,
                    behavior,
                    status: Status::Pending { run_at: now },
                    attempts: 0,
                    max_attempts,
                };
                (id, row)
            })
            .collect();
        Arc::new(Self {
            rows: Mutex::new(rows),
            effects: Mutex::default(),
        })
    }

    /// Lấy tối đa `free` job đang chờ, đánh dấu là của `worker`. (SQL thật: `store::claim`.)
    fn claim(&self, worker: &str, free: usize, lease: Duration) -> Vec<Row> {
        let now = Instant::now();
        let mut rows = self.rows.lock().unwrap();
        let mut claimed = Vec::new();
        for row in rows.values_mut() {
            if claimed.len() >= free {
                break;
            }
            if matches!(row.status, Status::Pending { run_at } if run_at <= now) {
                row.status = Status::Running {
                    worker: worker.to_string(),
                    lease_until: now + lease,
                };
                row.attempts += 1;
                claimed.push(row.clone());
            }
        }
        claimed
    }

    /// Ghi "xong". Chỉ được nếu job vẫn là của `worker` ở đúng lần chạy `attempt`.
    fn mark_done(&self, id: u64, worker: &str, attempt: u32) -> bool {
        let mut rows = self.rows.lock().unwrap();
        let Some(row) = rows.get_mut(&id) else {
            return false;
        };
        let mine = matches!(&row.status, Status::Running { worker: w, .. } if w == worker)
            && row.attempts == attempt;
        if mine {
            row.status = Status::Done;
        }
        mine
    }

    /// Ghi "lỗi": thử lại sau `RETRY_DELAY`, hoặc chết nếu hết số lần thử.
    fn mark_failed(&self, id: u64, worker: &str, attempt: u32) -> Failed {
        let mut rows = self.rows.lock().unwrap();
        let Some(row) = rows.get_mut(&id) else {
            return Failed::Stale;
        };
        let mine = matches!(&row.status, Status::Running { worker: w, .. } if w == worker)
            && row.attempts == attempt;
        if !mine {
            return Failed::Stale;
        }
        if row.attempts >= row.max_attempts {
            row.status = Status::Dead;
            Failed::Dead
        } else {
            row.status = Status::Pending {
                run_at: Instant::now() + RETRY_DELAY,
            };
            Failed::Retrying(RETRY_DELAY)
        }
    }

    /// Job nào hết lease (worker giữ nó đã chết hoặc bị đóng băng) thì trả về hàng đợi.
    fn reap(&self) -> Vec<(u64, String)> {
        let now = Instant::now();
        let mut rows = self.rows.lock().unwrap();
        let mut reaped = Vec::new();
        for row in rows.values_mut() {
            if let Status::Running {
                worker,
                lease_until,
            } = &row.status
                && *lease_until <= now
            {
                reaped.push((row.id, worker.clone()));
                row.status = Status::Pending { run_at: now };
            }
        }
        reaped
    }

    /// Khi worker tắt: trả mọi job nó đang giữ về hàng đợi, **không tính** lần chạy dở.
    fn release(&self, worker: &str) -> usize {
        let now = Instant::now();
        let mut rows = self.rows.lock().unwrap();
        let mut n = 0;
        for row in rows.values_mut() {
            if matches!(&row.status, Status::Running { worker: w, .. } if w == worker) {
                row.status = Status::Pending { run_at: now };
                row.attempts -= 1;
                n += 1;
            }
        }
        n
    }

    /// Không còn job nào chờ hoặc đang chạy.
    fn all_finished(&self) -> bool {
        let rows = self.rows.lock().unwrap();
        rows.values()
            .all(|r| matches!(r.status, Status::Done | Status::Dead))
    }

    fn show(&self, title: &str) {
        let rows = self.rows.lock().unwrap();
        let cells: Vec<String> = rows
            .values()
            .map(|r| {
                let state = match &r.status {
                    Status::Pending { .. } => "⏳ chờ".to_string(),
                    Status::Running { worker, .. } => format!("🏃 đang chạy ({worker})"),
                    Status::Done => "✅ xong".to_string(),
                    Status::Dead => "☠  chết".to_string(),
                };
                format!("#{} {state} [đã thử {}]", r.id, r.attempts)
            })
            .collect();
        say(0, "📋 DB", &format!("{title}: {}", cells.join(" | ")));
    }

    /// Kết luận cuối kịch bản: mỗi job có tác dụng thật mấy lần?
    fn conclude(&self) {
        self.show("trạng thái cuối");
        let effects = self.effects.lock().unwrap();
        let mut counts: BTreeMap<u64, Vec<&str>> = BTreeMap::new();
        for (id, worker) in effects.iter() {
            counts.entry(*id).or_default().push(worker);
        }
        if counts.is_empty() {
            say(0, "✉ tác dụng thật", "chưa job nào chạy tới cuối");
        }
        for (id, workers) in &counts {
            if workers.len() == 1 {
                say(
                    0,
                    "✉ tác dụng thật",
                    &format!("job #{id}: 1 lần (worker {}) ✔", workers[0]),
                );
            } else {
                say(
                    0,
                    "✉ tác dụng thật",
                    &format!(
                        "job #{id}: {} LẦN (worker {}) ✘ gửi email 2 lần, trừ tiền 2 lần...",
                        workers.len(),
                        workers.join(", ")
                    ),
                );
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Task chạy job (task "con")
// ---------------------------------------------------------------------------------------------

/// In dòng "bị abort" khi future của job bị hủy giữa chừng. Cho bạn *thấy* abort xảy ra.
struct Watch {
    id: u64,
    worker: String,
    completed: bool,
}

impl Drop for Watch {
    fn drop(&mut self) {
        // `panicking()`: panic cũng làm drop chạy, nhưng đó không phải là bị abort.
        if !self.completed && !std::thread::panicking() {
            say(
                2,
                &format!("job #{}@{}", self.id, self.worker),
                "🛑 task bị abort giữa chừng: dừng ngay, không chạy thêm dòng nào",
            );
        }
    }
}

async fn run_job(db: Arc<Db>, worker: String, id: u64, behavior: Behavior, attempt: u32) {
    let who = format!("job #{id}@{worker}");
    let mut watch = Watch {
        id,
        worker: worker.clone(),
        completed: false,
    };
    say(
        2,
        &who,
        &format!("bắt đầu (worker {worker}, lần {attempt})"),
    );
    match behavior {
        Behavior::Works(n) => sleep(ms(n)).await,
        Behavior::Hangs => {
            say(2, &who, "đang chờ một dịch vụ không bao giờ trả lời...");
            std::future::pending::<()>().await;
        }
        Behavior::Panics(n) => {
            sleep(ms(n)).await;
            // Hai kiểu panic: chuỗi cố định (&str) và chuỗi có biến (String).
            // `panic_message` của bạn phải đọc được cả hai.
            if id == 1 {
                panic!("hết hàng");
            } else {
                panic!("sản phẩm {id} lỗi");
            }
        }
    }
    db.effects.lock().unwrap().push((id, worker));
    watch.completed = true;
    say(
        2,
        &who,
        "✉ chạy tới cuối: TÁC DỤNG THẬT xảy ra (gửi email, trừ tiền...)",
    );
}

// ---------------------------------------------------------------------------------------------
// Task supervise (task "cha" của job): giống `supervise` trong worker.rs
// ---------------------------------------------------------------------------------------------

struct Supervise {
    db: Arc<Db>,
    worker: String,
    job: Row,
    job_timeout: Duration,
    /// Có dùng `AbortOnDrop` hay không. Framework: luôn có. Tắt để thấy chuyện gì xảy ra.
    guard: bool,
    permit: OwnedSemaphorePermit,
    finished: Arc<Notify>,
}

async fn supervise(s: Supervise) {
    let who = format!("supervise #{}@{}", s.job.id, s.worker);
    let (id, attempt) = (s.job.id, s.job.attempts);
    let run = tokio::spawn(run_job(
        s.db.clone(),
        s.worker.clone(),
        id,
        s.job.behavior,
        attempt,
    ));
    // `_abort` phải có tên, để sống tới cuối hàm. Xem Bài 2 của Ngày 14.
    let _abort = s.guard.then(|| AbortOnDrop(run.abort_handle()));
    say(
        1,
        &who,
        &format!("đã tạo task chạy job, chờ tối đa {:?}", s.job_timeout),
    );

    let result = match timeout(s.job_timeout, run).await {
        Ok(Ok(())) => Ok(()),
        Ok(Err(e)) if e.is_panic() => {
            Err(format!("job panicked: {}", panic_message(e.into_panic())))
        }
        Ok(Err(_)) => Err("job task was cancelled".to_string()),
        Err(_) => Err(format!("timed out after {:?}", s.job_timeout)),
    };

    // `record` trong worker.rs: ghi kết quả xuống database.
    match result {
        Ok(()) => {
            if s.db.mark_done(id, &s.worker, attempt) {
                say(1, &who, "ghi DB: ✅ xong");
            } else {
                say(
                    1,
                    &who,
                    "⚠ job xong nhưng đã thuộc worker khác (lease bị lấy) → KẾT QUẢ BỊ BỎ",
                );
            }
        }
        Err(error) => match s.db.mark_failed(id, &s.worker, attempt) {
            Failed::Retrying(d) => say(1, &who, &format!("❌ {error} → ghi DB: thử lại sau {d:?}")),
            Failed::Dead => say(
                1,
                &who,
                &format!("❌ {error} → ghi DB: ☠ hết số lần thử, job chết"),
            ),
            Failed::Stale => say(
                1,
                &who,
                &format!("❌ {error} → job đã thuộc worker khác, bỏ"),
            ),
        },
    }

    if s.guard {
        say(
            1,
            &who,
            "kết thúc → `_abort` bị hủy → AbortOnDrop gọi abort() lên task job (nếu còn chạy)",
        );
    } else {
        say(
            1,
            &who,
            "kết thúc → KHÔNG có AbortOnDrop: task job (nếu còn chạy) cứ chạy tiếp ngầm",
        );
    }
    drop(s.permit);
    s.finished.notify_one();
}

// ---------------------------------------------------------------------------------------------
// Worker: giống `Worker::run` và `drain` trong worker.rs
// ---------------------------------------------------------------------------------------------

#[derive(Clone)]
struct Worker {
    name: String,
    db: Arc<Db>,
    concurrency: usize,
    lease: Duration,
    job_timeout: Duration,
    poll: Duration,
    reap_every: Duration,
    guard: bool,
}

impl Worker {
    fn new(name: &str, db: &Arc<Db>) -> Self {
        Self {
            name: name.to_string(),
            db: db.clone(),
            concurrency: 2,
            lease: secs(30),
            job_timeout: secs(3),
            poll: ms(500),
            reap_every: secs(1),
            guard: true,
        }
    }

    fn start(self, shutdown: CancellationToken, grace: Duration) -> JoinHandle<()> {
        tokio::spawn(self.run(shutdown, grace))
    }

    async fn run(self, shutdown: CancellationToken, grace: Duration) {
        let me = format!("worker {}", self.name);
        say(
            0,
            &me,
            &format!(
                "khởi động: tối đa {} job cùng lúc, timeout job {:?}, lease {:?}{}",
                self.concurrency,
                self.job_timeout,
                self.lease,
                if self.guard {
                    ""
                } else {
                    ", KHÔNG có AbortOnDrop"
                }
            ),
        );
        let slots = Arc::new(Semaphore::new(self.concurrency));
        let finished = Arc::new(Notify::new());
        let mut tasks: JoinSet<()> = JoinSet::new();
        let mut next_reap = Instant::now();

        while !shutdown.is_cancelled() {
            while tasks.try_join_next().is_some() {}

            if Instant::now() >= next_reap {
                for (id, owner) in self.db.reap() {
                    say(
                        0,
                        &me,
                        &format!(
                            "🔎 reap: job #{id} của worker {owner} hết lease → trả về hàng đợi"
                        ),
                    );
                }
                next_reap = Instant::now() + self.reap_every;
            }

            let free = slots.available_permits();
            if free > 0 {
                for job in self.db.claim(&self.name, free, self.lease) {
                    let permit = slots
                        .clone()
                        .try_acquire_owned()
                        .expect("claim never returns more jobs than free slots");
                    say(
                        0,
                        &me,
                        &format!(
                            "claim job #{} (lần {}), vé còn lại {}/{} → tạo task supervise",
                            job.id,
                            job.attempts,
                            slots.available_permits(),
                            self.concurrency
                        ),
                    );
                    tasks.spawn(supervise(Supervise {
                        db: self.db.clone(),
                        worker: self.name.clone(),
                        job,
                        job_timeout: self.job_timeout,
                        guard: self.guard,
                        permit,
                        finished: finished.clone(),
                    }));
                }
            }

            let until_reap = next_reap.saturating_duration_since(Instant::now());
            if slots.available_permits() == 0 {
                // Hết vé: chờ một job xong (finished.notified) thay vì hỏi database liên tục.
                tokio::select! {
                    () = finished.notified() => {}
                    () = sleep(until_reap) => {}
                    () = shutdown.cancelled() => {}
                }
            } else {
                tokio::select! {
                    () = sleep(self.poll.min(until_reap)) => {}
                    () = shutdown.cancelled() => {}
                }
            }
        }

        say(0, &me, "nhận lệnh tắt → ngừng claim job mới");
        self.drain(&me, tasks, grace).await;
    }

    async fn drain(&self, me: &str, mut tasks: JoinSet<()>, grace: Duration) {
        // Bản demo dọn các task đã xong trước khi đếm, để dòng log không đếm nhầm.
        // (worker.rs đếm thẳng `tasks.len()`.)
        while tasks.try_join_next().is_some() {}
        let running = tasks.len();
        if running > 0 {
            say(
                0,
                me,
                &format!("chờ {running} job đang chạy, tối đa {grace:?} (ân hạn)"),
            );
            let all_done = async { while tasks.join_next().await.is_some() {} };
            if timeout(grace, all_done).await.is_err() {
                say(
                    0,
                    me,
                    &format!(
                        "⏰ hết ân hạn, còn {} job → tasks.shutdown(): hủy các task supervise",
                        tasks.len()
                    ),
                );
                tasks.shutdown().await;
            } else {
                say(0, me, "mọi job đang chạy đã xong trong ân hạn");
            }
        }
        let released = self.db.release(&self.name);
        say(
            0,
            me,
            &format!("release: trả {released} job chưa xong về hàng đợi (không tính lần chạy dở)"),
        );
        say(0, me, "worker dừng");
    }
}

// ---------------------------------------------------------------------------------------------
// Các kịch bản
// ---------------------------------------------------------------------------------------------

fn begin(title: &str, intro: &str) {
    *START.lock().unwrap() = Some(Instant::now());
    println!("\n{}", "=".repeat(96));
    println!("{title}");
    println!("{}", "=".repeat(96));
    println!("{intro}");
    println!("{}", "-".repeat(96));
}

async fn wait_until_finished(db: &Db) {
    while !db.all_finished() {
        sleep(ms(10)).await;
    }
}

/// Sau `after`, bật cờ tắt (như nhấn Ctrl-C hoặc `docker stop`).
fn shutdown_after(after: Duration) -> CancellationToken {
    let token = CancellationToken::new();
    let t = token.clone();
    tokio::spawn(async move {
        sleep(after).await;
        say(0, "🔔 hệ điều hành", "gửi SIGTERM / Ctrl-C tới worker");
        t.cancel();
    });
    token
}

/// 1. Bình thường.
async fn s1_normal() {
    begin(
        "KỊCH BẢN 1: bình thường: 5 job, mỗi lần tối đa 2 job chạy cùng lúc",
        "Nhìn: (a) worker chỉ claim khi còn vé; (b) mỗi job có một task supervise riêng, và mỗi\n\
         supervise tạo thêm một task chạy job (ba tầng thụt vào); (c) job xong thì trả vé và\n\
         đánh thức worker (finished.notify_one), nên job kế tiếp bắt đầu ngay.",
    );
    let jobs = vec![
        (1, Behavior::Works(1000)),
        (2, Behavior::Works(1000)),
        (3, Behavior::Works(2000)),
        (4, Behavior::Works(1000)),
        (5, Behavior::Works(1000)),
    ];
    let db = Db::new(jobs, 3);
    let stop = CancellationToken::new();
    let w = Worker::new("A", &db).start(stop.clone(), secs(5));
    wait_until_finished(&db).await;
    stop.cancel();
    w.await.unwrap();
    db.conclude();
}

/// 2. Job treo.
async fn s2_hang() {
    begin(
        "KỊCH BẢN 2: một job bị treo không làm treo cả worker",
        "Job #1 chờ mãi một dịch vụ không trả lời. Timeout của job là 2 giây, tối đa 2 lần thử.\n\
         Nhìn: job #1 chiếm MỘT vé suốt 2 giây, nhưng vé còn lại vẫn chạy #2 rồi #3. Hết 2 giây,\n\
         supervise ghi lỗi \"timed out\", `_abort` dừng task treo, job #1 được thử lại, treo tiếp,\n\
         lần 2 thì chết.",
    );
    let jobs = vec![
        (1, Behavior::Hangs),
        // (1, Behavior::Works(5000)),
        (2, Behavior::Works(1000)),
        (3, Behavior::Works(1000)),
    ];
    let db = Db::new(jobs, 2);
    let stop = CancellationToken::new();
    let mut w = Worker::new("A", &db);
    w.job_timeout = secs(2);
    // w.guard = true;
    let w = w.start(stop.clone(), secs(5));
    wait_until_finished(&db).await;
    stop.cancel();
    w.await.unwrap();
    db.conclude();
}

/// 3. Job panic.
async fn s3_panic() {
    begin(
        "KỊCH BẢN 3: job panic chỉ giết task của nó, worker vẫn sống",
        "Job #1 và #3 panic (một lỗi `unwrap()` quên xử lý). Mỗi job được chạy trong task riêng,\n\
         nên panic dừng đúng task đó; supervise nhận `JoinError` và đọc lý do bằng `panic_message`\n\
         (hàm bạn đã viết ở Bài 3). Job #2 bình thường, không bị ảnh hưởng.",
    );
    // Không in thông báo panic mặc định của Rust, để dòng thời gian dễ đọc.
    std::panic::set_hook(Box::new(|_| {}));
    let jobs = vec![
        (1, Behavior::Panics(500)),
        (2, Behavior::Works(1000)),
        (3, Behavior::Panics(700)),
    ];
    let db = Db::new(jobs, 2);
    let stop = CancellationToken::new();
    let w = Worker::new("A", &db).start(stop.clone(), secs(5));
    wait_until_finished(&db).await;
    stop.cancel();
    w.await.unwrap();
    let _ = std::panic::take_hook();
    db.conclude();
}

/// Phần chung của kịch bản 4, 5, 6: A tắt giữa chừng, rồi worker B (bản mới) chạy tiếp.
async fn deploy_story(
    jobs: Vec<(u64, Behavior)>,
    guard_a: bool,
    stop_at: Duration,
    grace: Duration,
    job_timeout: Duration,
) {
    let db = Db::new(jobs, 3);
    let stop = shutdown_after(stop_at);
    let mut a = Worker::new("A", &db);
    a.guard = guard_a;
    a.job_timeout = job_timeout;
    a.start(stop, grace).await.unwrap();
    db.show("sau khi worker A dừng");

    say(
        0,
        "🚀 deploy",
        "bản mới khởi động: worker B lấy tiếp các job còn lại",
    );
    let stop_b = CancellationToken::new();
    let mut b = Worker::new("B", &db);
    b.job_timeout = job_timeout;
    let b = b.start(stop_b.clone(), secs(5));
    wait_until_finished(&db).await;
    stop_b.cancel();
    b.await.unwrap();
    db.conclude();
}

/// 4. Tắt êm, mọi job xong trong ân hạn.
async fn s4_graceful() {
    begin(
        "KỊCH BẢN 4: tắt êm: job đang chạy kịp xong trong thời gian ân hạn",
        "Deploy bản mới lúc 1,5 giây: worker nhận SIGTERM. Ân hạn 3 giây.\n\
         Nhìn: (a) worker ngừng claim ngay; (b) job #2 và #3 đang chạy được làm xong (2,0 giây);\n\
         (c) #4, #5 chưa bao giờ được lấy nên vẫn là \"chờ\": không mất; (d) worker B của bản mới\n\
         lấy tiếp #4, #5.",
    );
    let jobs = vec![
        (1, Behavior::Works(1000)),
        (2, Behavior::Works(2000)),
        (3, Behavior::Works(1000)),
        (4, Behavior::Works(1000)),
        (5, Behavior::Works(1000)),
    ];
    deploy_story(jobs, true, ms(1500), secs(3), secs(10)).await;
}

/// 5. Hết ân hạn, có AbortOnDrop.
async fn s5_grace_over() {
    begin(
        "KỊCH BẢN 5: hết ân hạn: job dài bị dừng thật sự và được chạy lại ở worker mới",
        "Job #2 cần 6 giây. Worker nhận SIGTERM lúc 1,5 giây nhưng ân hạn chỉ 2 giây.\n\
         Nhìn: (a) lúc 3,5 giây worker gọi tasks.shutdown() → hủy supervise #2; (b) supervise bị\n\
         hủy thì biến `_abort` bị hủy theo → AbortOnDrop gọi abort() → dòng \"🛑 task bị abort\"\n\
         của job #2; (c) release trả #2 về hàng đợi; (d) worker B chạy #2 từ đầu: tác dụng thật\n\
         xảy ra ĐÚNG 1 LẦN.",
    );
    let jobs = vec![(1, Behavior::Works(1000)), (2, Behavior::Works(6000))];
    deploy_story(jobs, true, ms(1500), secs(2), secs(30)).await;
}

/// 6. Hết ân hạn, KHÔNG có AbortOnDrop.
async fn s6_no_guard() {
    begin(
        "KỊCH BẢN 6: như kịch bản 5, nhưng worker A KHÔNG có AbortOnDrop",
        "Cùng đề với kịch bản 5, chỉ bỏ AbortOnDrop (như khi bạn viết `let _ = ...` hoặc quên nó).\n\
         Nhìn: (a) lúc 3,5 giây supervise #2 bị hủy, nhưng KHÔNG có dòng \"🛑 task bị abort\":\n\
         task chạy job không bị dừng, nó chỉ mất người trông; (b) worker vẫn release #2 vì nó\n\
         tin rằng job đã dừng; (c) worker B chạy #2 lần nữa; (d) task \"ma\" của A chạy xong lúc\n\
         6 giây → job #2 có tác dụng thật HAI LẦN.",
    );
    let jobs = vec![(1, Behavior::Works(1000)), (2, Behavior::Works(6000))];
    deploy_story(jobs, false, ms(1500), secs(2), secs(30)).await;
}

/// 7. Worker chết đột ngột.
async fn s7_crash() {
    begin(
        "KỊCH BẢN 7: worker chết đột ngột (kill -9): job được cứu nhờ lease",
        "Worker A giữ job #1 và #2 (mỗi job 2 giây, lease 3 giây). Lúc 1 giây, A bị kill -9:\n\
         không còn dòng code nào chạy, kể cả drain và release. Database vẫn ghi \"đang chạy (A)\".\n\
         Nhìn: worker B (khởi động lúc 1,2 giây) cứ mỗi giây `reap`; tới khi lease của A hết hạn\n\
         (3 giây), B thấy, trả hai job về hàng đợi, và chạy chúng. Không job nào bị mất.\n\
         (Dòng \"🛑 task bị abort\" ở đây chỉ vì mô phỏng kill -9 bằng cách hủy các task; một tiến\n\
         trình thật bị giết thì biến mất, không in gì.)",
    );
    let jobs = vec![(1, Behavior::Works(2000)), (2, Behavior::Works(2000))];
    let db = Db::new(jobs, 3);

    let mut a = Worker::new("A", &db);
    a.lease = secs(3);
    let crash = CancellationToken::new();
    let crash_a = crash.clone();
    let a = tokio::spawn(async move {
        tokio::select! {
            () = crash_a.cancelled() => {
                say(0, "💥 worker A", "kill -9: tiến trình biến mất, không drain, không release");
            }
            () = a.run(CancellationToken::new(), secs(5)) => {}
        }
    });
    let crasher = tokio::spawn(async move {
        sleep(secs(1)).await;
        crash.cancel();
    });

    sleep(ms(1200)).await;
    db.show("A đã chết, DB vẫn thấy A đang giữ job");
    let stop_b = CancellationToken::new();
    let mut b = Worker::new("B", &db);
    b.lease = secs(3);
    let b = b.start(stop_b.clone(), secs(5));
    wait_until_finished(&db).await;
    stop_b.cancel();
    b.await.unwrap();
    a.await.unwrap();
    crasher.await.unwrap();
    db.conclude();
}

/// 8. Lease hết hạn khi worker còn sống nhưng bị đóng băng.
async fn s8_lease_taken() {
    begin(
        "KỊCH BẢN 8: lease bị lấy khi worker A chỉ bị đóng băng, không chết",
        "Job #1 cần 5 giây. Lease của A chỉ 2 giây. (Trong framework lease = timeout + 30 giây,\n\
         nên job chậm bị timeout cắt TRƯỚC khi lease hết. Kịch bản này mô phỏng một worker bị\n\
         đóng băng, ví dụ máy ảo bị tạm dừng hay mất mạng tới database: nó không cắt được job nữa,\n\
         lease hết, mà nó vẫn tưởng mình đang giữ job.)\n\
         Nhìn: (a) lúc 2,1 giây B reap (A không reap vì đang đóng băng) và lấy #1; (b) lúc 5 giây A xong, mark_done trả false:\n\
         \"KẾT QUẢ BỊ BỎ\"; (c) nhưng tác dụng thật đã xảy ra rồi: job #1 chạy HAI LẦN.\n\
         Đây là lý do job của framework phải idempotent (Ngày 46).",
    );
    let jobs = vec![(1, Behavior::Works(5000))];
    let db = Db::new(jobs, 3);
    let stop = CancellationToken::new();

    let mut a = Worker::new("A", &db);
    a.concurrency = 1;
    a.lease = secs(2);
    a.job_timeout = secs(10);
    // Worker bị đóng băng: vòng lặp của nó không chạy, nên nó không tự reap.
    a.reap_every = secs(1000);
    let a = a.start(stop.clone(), secs(5));

    sleep(ms(100)).await;
    let mut b = Worker::new("B", &db);
    b.concurrency = 1;
    b.lease = secs(30);
    b.job_timeout = secs(10);
    let b = b.start(stop.clone(), secs(5));

    wait_until_finished(&db).await;
    sleep(ms(500)).await;
    stop.cancel();
    a.await.unwrap();
    b.await.unwrap();
    db.conclude();
}

#[tokio::main(flavor = "current_thread", start_paused = true)]
async fn main() {
    let arg = std::env::args().nth(1).unwrap_or_default();
    match arg.as_str() {
        "1" => s1_normal().await,
        "2" => s2_hang().await,
        "3" => s3_panic().await,
        "4" => s4_graceful().await,
        "5" => s5_grace_over().await,
        "6" => s6_no_guard().await,
        "7" => s7_crash().await,
        "8" => s8_lease_taken().await,
        "all" => {
            s1_normal().await;
            s2_hang().await;
            s3_panic().await;
            s4_graceful().await;
            s5_grace_over().await;
            s6_no_guard().await;
            s7_crash().await;
            s8_lease_taken().await;
        }
        _ => {
            println!("Chạy: cargo run --example story -- <số>   (hoặc: all)\n");
            println!("  1  bình thường: 5 job, tối đa 2 job cùng lúc");
            println!("  2  một job bị treo không làm treo cả worker");
            println!("  3  job panic chỉ giết task của nó");
            println!("  4  tắt êm: job đang chạy kịp xong trong ân hạn");
            println!("  5  hết ân hạn: job dài bị dừng thật sự (có AbortOnDrop)");
            println!("  6  như 5 nhưng KHÔNG có AbortOnDrop: job chạy 2 lần");
            println!("  7  worker chết đột ngột (kill -9): job được cứu nhờ lease");
            println!("  8  lease bị lấy khi worker bị đóng băng: job chạy 2 lần");
        }
    }
}
