use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Barrier, RwLock};
use std::thread;

/// 演示版多线程 KV 句柄：内部封装 Arc<RwLock<...>> 与无锁 AtomicU64 指标
#[derive(Clone, Default)]
struct DemoKv {
    data: Arc<RwLock<HashMap<String, String>>>,
    reads: Arc<AtomicU64>,
    writes: Arc<AtomicU64>,
}

impl DemoKv {
    fn get(&self, key: &str) -> Option<String> {
        let guard = self.data.read().expect("rwlock poisoned");
        self.reads.fetch_add(1, Ordering::Relaxed);
        guard.get(key).cloned()
    }

    fn set(&self, key: String, val: String) {
        let mut guard = self.data.write().expect("rwlock poisoned");
        guard.insert(key, val);
        self.writes.fetch_add(1, Ordering::Relaxed);
    }

    fn cas(&self, key: &str, expected: Option<&str>, new_val: String) -> bool {
        let mut guard = self.data.write().expect("rwlock poisoned");
        if guard.get(key).map(String::as_str) == expected {
            guard.insert(key.to_string(), new_val);
            self.writes.fetch_add(1, Ordering::Relaxed);
            true
        } else {
            false
        }
    }
}

fn main() {
    println!("--- 1. 基础读写与廉价 Clone 共享句柄 ---");
    let kv = DemoKv::default();
    kv.set(String::from("app:name"), String::from("rust-kv"));
    let handle = kv.clone();
    println!("  clone 句柄读取 app:name = {:?}", handle.get("app:name"));

    // [反例 1] 同一线程持有 RwLock 读锁时再申请写锁会导致死锁:
    // let _r = kv.data.read().unwrap();
    // let _w = kv.data.write().unwrap(); // 永久死锁!

    // [反例 2] 如果未满足 Send + Sync，就无法放入 Arc<dyn Trait> 跨线程共享 (E0277):
    // trait NonThreadSafe { fn ping(&self); }
    // fn share(_: Arc<dyn NonThreadSafe + Send + Sync>) {}

    println!("\n--- 2. 使用 Barrier 制造高并发 CAS 递增竞争（无 sleep）---");
    let threads = 4;
    let increments_per_thread = 50;
    let barrier = Arc::new(Barrier::new(threads));

    let mut handles = Vec::new();
    for _ in 0..threads {
        let store = kv.clone();
        let b = Arc::clone(&barrier);
        handles.push(thread::spawn(move || {
            let mut retries = 0usize;
            b.wait();
            for _ in 0..increments_per_thread {
                loop {
                    let cur = store.get("hits");
                    let next = cur
                        .as_deref()
                        .map_or(1u64, |s| s.parse::<u64>().expect("valid u64") + 1);
                    if store.cas("hits", cur.as_deref(), next.to_string()) {
                        break;
                    }
                    retries += 1;
                }
            }
            retries
        }));
    }

    let total_retries: usize = handles
        .into_iter()
        .map(|h| h.join().expect("worker panicked"))
        .sum();

    println!(
        "  4 线程各 CAS 递增 50 次 -> hits = {:?} (并发重试次数 = {total_retries})",
        kv.get("hits")
    );
    println!(
        "  无锁指标快照: reads = {}, writes = {}",
        kv.reads.load(Ordering::Relaxed),
        kv.writes.load(Ordering::Relaxed)
    );
}
