use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

async fn simulated_rpc(name: &str, delay_ms: u64) -> String {
    tokio::time::sleep(Duration::from_millis(delay_ms)).await;
    format!("{name}({delay_ms}ms)")
}

fn is_prime(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    let mut d = 2;
    while d * d <= n {
        if n.is_multiple_of(d) {
            return false;
        }
        d += 1;
    }
    true
}

#[tokio::main]
async fn main() {
    println!("=== 1. tokio::join! 同任务并发编排 ===");
    let start = Instant::now();
    let (a, b) = tokio::join!(simulated_rpc("user-svc", 40), simulated_rpc("order-svc", 40));
    println!(
        "并发返回: {a}, {b}，总耗时 {:?}（远小于串行 80ms）",
        start.elapsed()
    );

    println!("\n=== 2. tokio::spawn 与 spawn_blocking 分工 ===");
    let shared_log = Arc::new(Mutex::new(Vec::<String>::new()));
    let log_for_task = Arc::clone(&shared_log);

    // 正确示范：缩小 std::sync::Mutex 临界区，绝不跨 .await 持锁
    let io_task = tokio::spawn(async move {
        let res = simulated_rpc("cache", 20).await;
        {
            let mut guard = log_for_task.lock().expect("lock poisoned");
            guard.push(res.clone());
        } // guard 在此立刻释放！
        res
    });

    // CPU 密集型任务卸载到阻塞线程池
    let cpu_task = tokio::task::spawn_blocking(|| {
        (2..20_000u64).filter(|&n| is_prime(n)).count()
    });

    let (io_res, prime_count) = tokio::join!(io_task, cpu_task);
    println!(
        "IO 任务: {}, CPU 素数统计: {}, 共享日志: {:?}",
        io_res.expect("io task panicked"),
        prime_count.expect("cpu task panicked"),
        shared_log.lock().expect("lock")
    );

    println!("\n=== 3. tokio::select! 竞态与 tokio::time::timeout ===");
    let winner = tokio::select! {
        fast = simulated_rpc("replica-fast", 15) => fast,
        slow = simulated_rpc("replica-slow", 120) => slow,
    };
    println!("select! 胜出分支（另一分支已自动取消）: {winner}");

    match tokio::time::timeout(Duration::from_millis(25), simulated_rpc("slow-api", 100)).await {
        Ok(val) => println!("未超时: {val}"),
        Err(_) => println!("请求在 25ms 后超时并自动取消！"),
    }

    // [反例 1] 跨 .await 持有 std::sync::MutexGuard：无法通过 tokio::spawn 的 Send 检查且易死锁！
    // let lock = Arc::new(Mutex::new(0));
    // tokio::spawn(async move {
    //     let mut g = lock.lock().unwrap();
    //     tokio::time::sleep(Duration::from_millis(10)).await; // 编译报错：MutexGuard is not Send
    //     *g += 1;
    // });

    // [反例 2] 在异步任务中直接调用 std::thread::sleep 会卡死整个 Tokio 工作线程！
    // tokio::spawn(async {
    //     std::thread::sleep(Duration::from_secs(5)); // 严重错误！请用 tokio::time::sleep
    // });
}
