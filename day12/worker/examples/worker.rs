//! Thử worker bằng tay: `cargo run --example worker`, đợi vài job xong, nhấn Ctrl-C.
//! Thử nhấn Ctrl-C lúc job dài (3 giây) đang chạy để thấy job bị trả lại.

use std::time::Duration;

use tokio::sync::{mpsc, watch};
use worker::worker::{Job, run_worker};

#[tokio::main]
async fn main() {
    let (tx, rx) = mpsc::channel(100);
    for id in 1..=20 {
        // Job 4, 8, 12... chạy 3 giây; các job khác 1 giây.
        let duration_ms = if id % 4 == 0 { 3_000 } else { 1_000 };
        tx.send(Job { id, duration_ms }).await.unwrap();
    }

    let (stop_tx, stop) = watch::channel(false);
    tokio::spawn(async move {
        tokio::signal::ctrl_c().await.expect("listen for Ctrl-C");
        println!("\nCtrl-C: stopping, running job has 2 s to finish");
        let _ = stop_tx.send(true);
        std::future::pending::<()>().await;
    });

    println!("worker started, press Ctrl-C to stop");
    let report = run_worker(rx, stop, Duration::from_secs(2)).await;
    println!("done:     {:?}", report.done);
    println!("requeued: {:?}", report.requeued);
}
