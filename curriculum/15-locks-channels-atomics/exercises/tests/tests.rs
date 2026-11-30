use std::sync::{Arc, Barrier};
use std::thread;

use lesson15_exercises::{
    AtomicStats, ConcurrentCounter, fan_in_compute, map_with_worker_pool,
};

#[test]
fn test_concurrent_counter_multi_thread() {
    let counter = ConcurrentCounter::new();
    let num_threads = 8;
    let iters = 500;
    let barrier = Arc::new(Barrier::new(num_threads));

    let mut handles = Vec::new();
    for tid in 0..num_threads {
        let c = counter.clone();
        let b = Arc::clone(&barrier);
        handles.push(thread::spawn(move || {
            b.wait();
            let bucket = if tid % 2 == 0 { "even" } else { "odd" };
            for _ in 0..iters {
                c.increment(bucket, 1);
                c.increment("all", 2);
            }
        }));
    }

    for h in handles {
        h.join().expect("worker thread panicked");
    }

    assert_eq!(counter.get("even"), 4 * iters);
    assert_eq!(counter.get("odd"), 4 * iters);
    assert_eq!(counter.get("all"), 8 * iters * 2);
    assert_eq!(counter.get("missing"), 0);
    assert_eq!(counter.total(), 8 * iters + 8 * iters * 2);
}

#[test]
fn test_fan_in_compute() {
    assert_eq!(fan_in_compute(Vec::new()), 0);
    assert_eq!(fan_in_compute(vec![vec![]]), 0);
    assert_eq!(
        fan_in_compute(vec![
            vec![1, 2, 3, 4],
            vec![-5, 10, 15],
            vec![100],
            vec![-30, -20],
        ]),
        80
    );
}

#[test]
fn test_map_with_worker_pool_preserves_order() {
    let empty: Vec<i32> = map_with_worker_pool(Vec::<i32>::new(), 4, |x| x * 2);
    assert!(empty.is_empty());

    let inputs: Vec<i32> = (0..120).collect();
    let outputs = map_with_worker_pool(inputs.clone(), 4, |x| format!("item-{:03}", x * x));
    let expected: Vec<String> = inputs.iter().map(|x| format!("item-{:03}", x * x)).collect();
    assert_eq!(outputs, expected);

    // 验证 workers=0 边界能自动规范化为 1 而不 panic 或卡死
    let single_worker = map_with_worker_pool(vec![10, 20, 30], 0, |x| x + 1);
    assert_eq!(single_worker, vec![11, 21, 31]);
}

#[test]
fn test_atomic_stats_and_single_winner_seal() {
    let stats = Arc::new(AtomicStats::new());
    let num_threads = 8;
    let iters = 300u64;

    // 阶段 1：并发写入统计
    let barrier_record = Arc::new(Barrier::new(num_threads));
    let mut handles = Vec::new();
    for _ in 0..num_threads {
        let s = Arc::clone(&stats);
        let b = Arc::clone(&barrier_record);
        handles.push(thread::spawn(move || {
            b.wait();
            for i in 0..iters {
                assert!(s.record_request(i % 3 == 0));
            }
        }));
    }
    for h in handles {
        h.join().expect("record thread panicked");
    }

    assert!(!stats.is_sealed());
    let (total, succeeded) = stats.snapshot();
    assert_eq!(total, num_threads as u64 * iters);
    assert_eq!(succeeded, num_threads as u64 * (iters / 3));

    // 阶段 2：8 个线程同时冲线竞争 try_seal()，必须恰好 1 个胜出
    let barrier_seal = Arc::new(Barrier::new(num_threads));
    let mut seal_handles = Vec::new();
    for _ in 0..num_threads {
        let s = Arc::clone(&stats);
        let b = Arc::clone(&barrier_seal);
        seal_handles.push(thread::spawn(move || {
            b.wait();
            s.try_seal()
        }));
    }
    let winners: usize = seal_handles
        .into_iter()
        .map(|h| usize::from(h.join().expect("seal thread panicked")))
        .sum();
    assert_eq!(winners, 1, "并发竞争 try_seal() 必须恰好只有 1 个线程返回 true");
    assert!(stats.is_sealed());

    // 阶段 3：封存后所有新请求均被拒绝，计数保持不变
    assert!(!stats.record_request(true));
    assert!(!stats.record_request(false));
    assert_eq!(stats.snapshot(), (total, succeeded));
}
