use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, RwLock, mpsc};
use std::thread;

fn main() {
    println!("--- 1. Arc<Mutex<T>> 共享可变状态 ---");
    let counter = Arc::new(Mutex::new(0u64));
    let mut handles = Vec::new();
    for _ in 0..4 {
        let counter = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            for _ in 0..1_000 {
                let mut guard = counter.lock().expect("mutex poisoned");
                *guard += 1;
                // guard 在每次迭代结束自动 Drop，缩短持锁时间
            }
        }));
    }
    for h in handles {
        h.join().expect("worker panicked");
    }
    println!("  4 线程各加 1000 次结果: {}", *counter.lock().expect("lock"));

    // [反例 1] MutexGuard 不是 Send，不能跨线程移交锁守卫 (E0277):
    // let guard = counter.lock().unwrap();
    // thread::spawn(move || { let _ = guard; });

    // [反例 2] 同一线程不可重入 Mutex，下面两行连续加锁会永久死锁:
    // let _g1 = counter.lock().unwrap();
    // let _g2 = counter.lock().unwrap();

    println!("\n--- 2. Arc<RwLock<T>> 多读单写 ---");
    let config = Arc::new(RwLock::new(String::from("v1")));
    {
        let r1 = config.read().expect("read lock");
        let r2 = config.read().expect("read lock");
        println!("  并发读共享视图: r1={r1}, r2={r2}");
    } // 必须释放全部读锁，才能获取写锁
    {
        let mut w = config.write().expect("write lock");
        *w = String::from("v2");
    }
    println!("  写入更新后: {}", config.read().expect("read lock"));

    println!("\n--- 3. mpsc::sync_channel（有界背压 + 优雅关闭）---");
    let (tx, rx) = mpsc::sync_channel::<(usize, usize)>(2);
    let mut producers = Vec::new();
    for worker_id in 0..3 {
        let tx_worker = tx.clone();
        producers.push(thread::spawn(move || {
            for seq in 0..2 {
                tx_worker
                    .send((worker_id, seq))
                    .expect("receiver still alive");
            }
        }));
    }
    // 极其关键：丢弃主线程持有的原始 tx，否则 rx 循环永远不会结束！
    drop(tx);

    let mut received = Vec::new();
    for msg in rx {
        received.push(msg);
    }
    for p in producers {
        p.join().expect("producer panicked");
    }
    println!("  共收到 {} 条消息（通道已优雅关闭）: {received:?}", received.len());

    println!("\n--- 4. Atomic 计数器与 Release/Acquire 发布 ---");
    let published_data = Arc::new(AtomicUsize::new(0));
    let ready = Arc::new(AtomicBool::new(false));

    let data_w = Arc::clone(&published_data);
    let ready_w = Arc::clone(&ready);
    let writer = thread::spawn(move || {
        data_w.store(2024, Ordering::Relaxed);
        // Release 保证上面的写入在 ready=true 之前对消费线程可见
        ready_w.store(true, Ordering::Release);
    });

    while !ready.load(Ordering::Acquire) {
        thread::yield_now();
    }
    // Acquire 与 Release 配对，保证这里一定读到 2024
    let observed = published_data.load(Ordering::Relaxed);
    writer.join().expect("writer panicked");
    println!("  Release/Acquire 同步读到值: {observed}");
}
