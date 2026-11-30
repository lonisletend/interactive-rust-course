use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;

#[derive(Debug, Clone, Default)]
pub struct ConcurrentCounter {
    inner: Arc<Mutex<HashMap<String, usize>>>,
}

impl ConcurrentCounter {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn increment(&self, key: &str, delta: usize) {
        let mut map = self
            .inner
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        *map.entry(key.to_string()).or_insert(0) += delta;
    }

    pub fn get(&self, key: &str) -> usize {
        let map = self
            .inner
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        map.get(key).copied().unwrap_or(0)
    }

    pub fn total(&self) -> usize {
        let map = self
            .inner
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        map.values().sum()
    }
}

pub fn fan_in_compute(inputs: Vec<Vec<i64>>) -> i64 {
    if inputs.is_empty() {
        return 0;
    }

    let (tx, rx) = mpsc::channel();
    let mut handles = Vec::with_capacity(inputs.len());

    for batch in inputs {
        let tx_batch = tx.clone();
        handles.push(thread::spawn(move || {
            let partial: i64 = batch.into_iter().sum();
            let _ = tx_batch.send(partial);
        }));
    }
    // 释放原始发送端，使所有生产者退出后 rx 迭代自然结束
    drop(tx);

    let total: i64 = rx.into_iter().sum();
    for handle in handles {
        handle.join().expect("producer thread panicked");
    }
    total
}

pub fn map_with_worker_pool<T, R, F>(items: Vec<T>, workers: usize, f: F) -> Vec<R>
where
    T: Send + 'static,
    R: Send + 'static,
    F: Fn(T) -> R + Send + Sync + 'static,
{
    if items.is_empty() {
        return Vec::new();
    }

    let worker_count = workers.clamp(1, items.len());
    let (job_tx, job_rx) = mpsc::channel::<(usize, T)>();
    let (res_tx, res_rx) = mpsc::channel::<(usize, R)>();

    let job_rx = Arc::new(Mutex::new(job_rx));
    let func = Arc::new(f);

    let mut handles = Vec::with_capacity(worker_count);
    for _ in 0..worker_count {
        let rx_clone = Arc::clone(&job_rx);
        let tx_clone = res_tx.clone();
        let func_clone = Arc::clone(&func);

        handles.push(thread::spawn(move || {
            loop {
                let next_job = {
                    let guard = rx_clone
                        .lock()
                        .unwrap_or_else(|poisoned| poisoned.into_inner());
                    guard.recv()
                };
                match next_job {
                    Ok((idx, item)) => {
                        let output = func_clone(item);
                        if tx_clone.send((idx, output)).is_err() {
                            break;
                        }
                    }
                    Err(_) => break,
                }
            }
        }));
    }
    drop(res_tx);

    let len = items.len();
    for (idx, item) in items.into_iter().enumerate() {
        job_tx.send((idx, item)).expect("worker pool shut down early");
    }
    drop(job_tx);

    let mut indexed_results = Vec::with_capacity(len);
    for pair in res_rx {
        indexed_results.push(pair);
    }

    for handle in handles {
        handle.join().expect("worker thread panicked");
    }

    indexed_results.sort_by_key(|(idx, _)| *idx);
    indexed_results.into_iter().map(|(_, val)| val).collect()
}

#[derive(Debug, Default)]
pub struct AtomicStats {
    total: AtomicU64,
    succeeded: AtomicU64,
    sealed: AtomicBool,
}

impl AtomicStats {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn record_request(&self, success: bool) -> bool {
        if self.sealed.load(Ordering::Acquire) {
            return false;
        }
        self.total.fetch_add(1, Ordering::Relaxed);
        if success {
            self.succeeded.fetch_add(1, Ordering::Relaxed);
        }
        true
    }

    pub fn try_seal(&self) -> bool {
        self.sealed
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .is_ok()
    }

    pub fn is_sealed(&self) -> bool {
        self.sealed.load(Ordering::Acquire)
    }

    pub fn snapshot(&self) -> (u64, u64) {
        (
            self.total.load(Ordering::Relaxed),
            self.succeeded.load(Ordering::Relaxed),
        )
    }
}
