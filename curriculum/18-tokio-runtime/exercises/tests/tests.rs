use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use lesson18_exercises::{
    parallel_squares_blocking, race_first_ok, run_both_concurrently, with_timeout_fallback,
};

#[tokio::test]
async fn test_run_both_concurrently_is_parallel_not_serial() {
    let start = Instant::now();
    let (a, b) = run_both_concurrently(
        async {
            tokio::time::sleep(Duration::from_millis(50)).await;
            "left"
        },
        async {
            tokio::time::sleep(Duration::from_millis(50)).await;
            42
        },
    )
    .await;
    let elapsed = start.elapsed();

    assert_eq!((a, b), ("left", 42));
    assert!(
        elapsed < Duration::from_millis(90),
        "应当并发执行（约 50ms），但实际耗时 {elapsed:?}（疑似串行）"
    );
}

#[tokio::test]
async fn test_with_timeout_fallback() {
    let fast = with_timeout_fallback(
        Duration::from_millis(200),
        async {
            tokio::time::sleep(Duration::from_millis(10)).await;
            "ok"
        },
        "timeout",
    )
    .await;
    assert_eq!(fast, "ok");

    let slow = with_timeout_fallback(
        Duration::from_millis(20),
        async {
            tokio::time::sleep(Duration::from_millis(500)).await;
            "too-late"
        },
        "fallback",
    )
    .await;
    assert_eq!(slow, "fallback");
}

#[tokio::test]
async fn test_parallel_squares_blocking_preserves_order() {
    let input = vec![0, 3, 10, 7, 12, u64::MAX];
    let output = parallel_squares_blocking(input).await;
    assert_eq!(output, vec![0, 9, 100, 49, 144, u64::MAX]);
}

#[tokio::test]
async fn test_race_first_ok_cancellation_and_failover() {
    // 场景 1：快的先 Ok，慢分支应当被取消（不会执行到标志位写入）
    let slow_finished = Arc::new(AtomicBool::new(false));
    let slow_flag = Arc::clone(&slow_finished);

    let winner: Result<&str, (&str, &str)> = race_first_ok(
        async {
            tokio::time::sleep(Duration::from_millis(15)).await;
            Ok("fast-primary")
        },
        async move {
            tokio::time::sleep(Duration::from_millis(200)).await;
            slow_flag.store(true, Ordering::SeqCst);
            Ok("slow-backup")
        },
    )
    .await;
    assert_eq!(winner, Ok("fast-primary"));
    assert!(!slow_finished.load(Ordering::SeqCst));

    // 场景 2：快的先失败，等待慢分支成功兜底
    let failover: Result<&str, (&str, &str)> = race_first_ok(
        async {
            tokio::time::sleep(Duration::from_millis(10)).await;
            Err("primary-down")
        },
        async {
            tokio::time::sleep(Duration::from_millis(30)).await;
            Ok("backup-ok")
        },
    )
    .await;
    assert_eq!(failover, Ok("backup-ok"));

    // 场景 3：双双失败，错误元组必须保持 (f1_err, f2_err) 顺序（即使 f2 先失败！）
    let both_err: Result<i32, (&str, &str)> = race_first_ok(
        async {
            tokio::time::sleep(Duration::from_millis(30)).await;
            Err("err-f1")
        },
        async {
            tokio::time::sleep(Duration::from_millis(10)).await;
            Err("err-f2")
        },
    )
    .await;
    assert_eq!(both_err, Err(("err-f1", "err-f2")));
}
