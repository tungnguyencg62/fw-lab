//! Mảnh 3. `Worker::run`: vòng lặp chính và tắt êm. Đề: `DE_BAI.md`, mục "Mảnh 3".

use std::sync::Arc;
use std::time::Duration;

use tokio::time::Instant;
use tokio::{
    sync::{Notify, Semaphore},
    task::JoinSet,
};
use tokio_util::sync::CancellationToken;

use crate::queue::Queue;

#[derive(Debug, Clone)]
pub struct Config {
    /// Số job chạy cùng lúc tối đa. `0` coi như `1`.
    pub concurrency: usize,
    /// Một job được claim thì được giữ trong khoảng này; quá hạn mà chưa xong thì bị `reap`.
    pub lease: Duration,
    /// Mỗi job được chạy tối đa khoảng này.
    pub job_timeout: Duration,
    /// Khi còn vé trống mà chưa có job nào: chờ khoảng này rồi hỏi lại.
    pub poll: Duration,
    /// Cứ mỗi khoảng này thì `queue.reap()` một lần.
    pub reap_every: Duration,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            concurrency: 2,
            lease: Duration::from_secs(30),
            job_timeout: Duration::from_secs(3),
            poll: Duration::from_millis(500),
            reap_every: Duration::from_secs(1),
        }
    }
}

pub struct Worker {
    name: String,
    queue: Arc<Queue>,
    config: Config,
}

impl Worker {
    /// ĐÃ VIẾT SẴN.
    pub fn new(name: &str, queue: Arc<Queue>, config: Config) -> Self {
        Self {
            name: name.to_string(),
            queue,
            config,
        }
    }

    /// Chạy tới khi `shutdown` bị hủy, rồi tắt êm. Hành vi: xem `DE_BAI.md`, "Mảnh 3".
    pub async fn run(self, shutdown: CancellationToken, grace: Duration) {
        let concurrency = self.config.concurrency.max(1);
        let slots = Arc::new(Semaphore::new(concurrency));
        let finished = Arc::new(Notify::new());
        let mut tasks = JoinSet::new();
        let mut next_reap = Instant::now();

        while !shutdown.is_cancelled() {
            while tasks.try_join_next().is_some() {}

            if Instant::now() >= next_reap {
                self.queue.reap();
                next_reap = Instant::now() + self.config.reap_every;
            }

            let free = slots.available_permits();
            if free > 0 {
                // let claimed_jobs = self.queue.claim(&self.name, free, self.config.lease);

                for job in self.queue.claim(&self.name, free, self.config.lease) {
                    let permit = slots
                        .clone()
                        .try_acquire_owned()
                        .expect("claim never returns more jobs than free slots");
                    tasks.spawn(crate::supervise::supervise(
                        self.queue.clone(),
                        self.name.clone(),
                        job,
                        self.config.job_timeout,
                        permit,
                        finished.clone(),
                    ));
                }
            }
            let until_reap = next_reap.saturating_duration_since(Instant::now());

            if slots.available_permits() == 0 {
                tokio::select! {
                    () = finished.notified() => {},
                    () = tokio::time::sleep(until_reap) => {},
                    () = shutdown.cancelled() => {}
                }
            } else {
                let wait_time = self.config.poll.min(until_reap);
                tokio::select! {
                    () = tokio::time::sleep(wait_time) => {}
                    () = shutdown.cancelled() => {}
                }
            }
        }

        if !tasks.is_empty() {
            let all_done = async { while tasks.join_next().await.is_some() {} };

            if tokio::time::timeout(grace, all_done).await.is_err() {
                tasks.shutdown().await
            }
        }
        self.queue.release(&self.name);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::job::Behavior::{Hangs, Panics, Works};
    use crate::queue::Status;
    use tokio::time::{Instant, sleep};

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    fn secs(n: u64) -> Duration {
        Duration::from_secs(n)
    }

    /// Chờ tới khi mọi job xong. Quá 120 giây (thời gian ảo) thì thất bại thay vì treo mãi:
    /// việc đó xảy ra khi worker chưa viết xong hoặc làm sai.
    async fn wait_until_finished(queue: &Queue) {
        let wait = async {
            while !queue.all_finished() {
                sleep(ms(10)).await;
            }
        };
        tokio::time::timeout(secs(120), wait)
            .await
            .expect("quá 120 giây (ảo) mà job chưa xong: worker không làm xong việc");
    }

    /// Bật cờ tắt sau `after`.
    fn cancel_after(after: Duration) -> CancellationToken {
        let token = CancellationToken::new();
        let t = token.clone();
        tokio::spawn(async move {
            sleep(after).await;
            t.cancel();
        });
        token
    }

    /// Sau khi một worker đã tắt: không còn job nào ở trạng thái `Running`.
    fn assert_none_running(queue: &Queue, ids: std::ops::RangeInclusive<u64>) {
        for id in ids {
            let row = queue.row(id).unwrap();
            assert!(
                !matches!(row.status, Status::Running { .. }),
                "job #{id} vẫn ở trạng thái Running sau khi worker tắt"
            );
        }
    }

    // 1 ----------------------------------------------------------------------------------

    #[tokio::test(start_paused = true)]
    async fn runs_every_job_once_with_bounded_concurrency() {
        let jobs = (1..=5).map(|id| (id, Works(1000))).collect();
        let queue = Queue::new(jobs, 3);
        let stop = CancellationToken::new();
        let worker = Worker::new("A", queue.clone(), Config::default());
        let handle = tokio::spawn(worker.run(stop.clone(), secs(5)));

        wait_until_finished(&queue).await;
        stop.cancel();
        handle.await.unwrap();

        for id in 1..=5 {
            assert_eq!(queue.row(id).unwrap().status, Status::Done, "job #{id}");
        }
        assert_eq!(queue.effects().len(), 5);
        assert_eq!(
            queue.max_running(),
            2,
            "đúng 2 job chạy cùng lúc, không hơn không kém"
        );
    }

    // 2 ----------------------------------------------------------------------------------

    #[tokio::test(start_paused = true)]
    async fn a_hung_job_times_out_and_the_others_carry_on() {
        let queue = Queue::new(vec![(1, Hangs), (2, Works(1000)), (3, Works(1000))], 2);
        let config = Config {
            job_timeout: secs(2),
            ..Config::default()
        };
        let stop = CancellationToken::new();
        let handle =
            tokio::spawn(Worker::new("A", queue.clone(), config).run(stop.clone(), secs(5)));

        wait_until_finished(&queue).await;
        stop.cancel();
        handle.await.unwrap();
        sleep(ms(10)).await; // để task bị abort kịp dừng

        let hung = queue.row(1).unwrap();
        assert_eq!(hung.status, Status::Dead);
        assert_eq!(hung.attempts, 2);
        assert_eq!(hung.last_error.as_deref(), Some("timed out after 2s"));
        assert_eq!(queue.row(2).unwrap().status, Status::Done);
        assert_eq!(queue.row(3).unwrap().status, Status::Done);
        assert_eq!(queue.running(), 0, "task treo phải bị dừng thật sự");
    }

    // 3 ----------------------------------------------------------------------------------

    #[tokio::test(start_paused = true)]
    async fn a_panic_is_recorded_and_does_not_stop_the_worker() {
        let queue = Queue::new(vec![(1, Panics(500)), (2, Works(1000))], 1);
        let stop = CancellationToken::new();
        let handle = tokio::spawn(
            Worker::new("A", queue.clone(), Config::default()).run(stop.clone(), secs(5)),
        );

        wait_until_finished(&queue).await;
        stop.cancel();
        handle.await.unwrap();

        let row = queue.row(1).unwrap();
        assert_eq!(row.status, Status::Dead);
        assert_eq!(row.last_error.as_deref(), Some("job panicked: hết hàng"));
        assert_eq!(queue.row(2).unwrap().status, Status::Done);
    }

    // 4 ----------------------------------------------------------------------------------

    #[tokio::test(start_paused = true)]
    async fn graceful_shutdown_lets_running_jobs_finish() {
        let jobs = vec![
            (1, Works(1000)),
            (2, Works(2000)),
            (3, Works(1000)),
            (4, Works(1000)),
            (5, Works(1000)),
        ];
        let queue = Queue::new(jobs, 3);
        let stop = cancel_after(ms(1500));
        let worker = Worker::new("A", queue.clone(), Config::default());
        let start = Instant::now();
        worker.run(stop, secs(3)).await;

        // Hai job đang chạy lúc 1,5 giây phải được làm xong (lúc 2,0 giây), không bị hủy.
        assert!(
            start.elapsed() <= ms(2600),
            "tắt chậm: {:?}",
            start.elapsed()
        );
        assert_eq!(queue.row(1).unwrap().status, Status::Done);
        assert_eq!(queue.row(2).unwrap().status, Status::Done);
        assert_none_running(&queue, 1..=5);
        // Job chưa bao giờ được lấy thì vẫn chờ, không mất.
        for id in [4, 5] {
            let row = queue.row(id).unwrap();
            assert!(matches!(row.status, Status::Pending { .. }), "job #{id}");
            assert_eq!(row.attempts, 0);
        }
    }

    // 5 ----------------------------------------------------------------------------------

    #[tokio::test(start_paused = true)]
    async fn after_the_grace_period_the_job_is_stopped_and_released() {
        let queue = Queue::new(vec![(1, Works(1000)), (2, Works(6000))], 3);
        let config = Config {
            job_timeout: secs(30),
            ..Config::default()
        };
        let stop = cancel_after(ms(1500));
        Worker::new("A", queue.clone(), config.clone())
            .run(stop, secs(2))
            .await;

        let row = queue.row(2).unwrap();
        assert!(
            matches!(row.status, Status::Pending { .. }),
            "{:?}",
            row.status
        );
        assert_eq!(row.attempts, 0, "lần chạy dở không được tính");

        // Nếu task của job không bị dừng, nó sẽ chạy xong lúc 6 giây và gây tác dụng thật.
        sleep(secs(10)).await;
        assert_eq!(queue.effects(), vec![(1, "A".to_string())]);
        assert_eq!(queue.running(), 0);

        // Worker mới lấy tiếp và chạy đúng 1 lần.
        let stop_b = CancellationToken::new();
        let b = tokio::spawn(Worker::new("B", queue.clone(), config).run(stop_b.clone(), secs(5)));
        wait_until_finished(&queue).await;
        stop_b.cancel();
        b.await.unwrap();
        assert_eq!(
            queue.effects(),
            vec![(1, "A".to_string()), (2, "B".to_string())]
        );
    }

    // 7 ----------------------------------------------------------------------------------

    #[tokio::test(start_paused = true)]
    async fn a_dead_worker_is_recovered_by_the_lease() {
        let queue = Queue::new(vec![(1, Works(2000)), (2, Works(2000))], 3);
        let config = Config {
            lease: secs(3),
            ..Config::default()
        };

        // Worker A bị "kill -9" lúc 1 giây: future của nó bị bỏ, không drain, không release.
        let a = Worker::new("A", queue.clone(), config.clone());
        let crash = cancel_after(secs(1));
        let a = tokio::spawn(async move {
            tokio::select! {
                () = crash.cancelled() => {}
                () = a.run(CancellationToken::new(), secs(5)) => {}
            }
        });
        sleep(ms(1200)).await;
        a.await.unwrap();
        assert!(matches!(
            queue.row(1).unwrap().status,
            Status::Running { .. }
        ));

        let stop_b = CancellationToken::new();
        let b = tokio::spawn(Worker::new("B", queue.clone(), config).run(stop_b.clone(), secs(5)));
        wait_until_finished(&queue).await;
        stop_b.cancel();
        b.await.unwrap();

        let mut effects = queue.effects();
        effects.sort();
        assert_eq!(effects, vec![(1, "B".to_string()), (2, "B".to_string())]);
        assert_eq!(queue.row(1).unwrap().attempts, 2);
    }

    // 8 ----------------------------------------------------------------------------------

    #[tokio::test(start_paused = true)]
    async fn a_result_that_arrives_after_the_lease_was_taken_is_ignored() {
        let queue = Queue::new(vec![(1, Works(5000))], 3);
        let slow = Config {
            concurrency: 1,
            lease: secs(2),
            job_timeout: secs(10),
            reap_every: secs(1000), // A bị "đóng băng": nó không tự reap
            ..Config::default()
        };
        let fast = Config {
            concurrency: 1,
            lease: secs(30),
            job_timeout: secs(10),
            ..Config::default()
        };
        let stop = CancellationToken::new();
        let a = tokio::spawn(Worker::new("A", queue.clone(), slow).run(stop.clone(), secs(5)));
        sleep(ms(100)).await;
        let b = tokio::spawn(Worker::new("B", queue.clone(), fast).run(stop.clone(), secs(5)));

        // Lúc 6,1 giây: A đã xong job (5,0 giây) nhưng nó không còn giữ job, nên không ghi đè.
        sleep(secs(6)).await;
        let row = queue.row(1).unwrap();
        assert!(
            matches!(&row.status, Status::Running { worker, .. } if worker == "B"),
            "kết quả muộn của A đã ghi đè trạng thái: {:?}",
            row.status
        );

        wait_until_finished(&queue).await;
        stop.cancel();
        a.await.unwrap();
        b.await.unwrap();
        let row = queue.row(1).unwrap();
        assert_eq!(row.status, Status::Done);
        assert_eq!(row.attempts, 2);
        assert_eq!(
            queue.effects().len(),
            2,
            "job chạy hai lần: lý do job phải idempotent"
        );
    }
}
