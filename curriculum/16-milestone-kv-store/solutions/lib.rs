use std::collections::HashMap;
use std::error::Error;
use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, RwLock};

pub const MAX_KEY_LEN: usize = 256;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KvError {
    EmptyKey,
    KeyTooLong { max: usize, actual: usize },
    LockPoisoned,
}

impl fmt::Display for KvError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            KvError::EmptyKey => write!(f, "key must not be empty"),
            KvError::KeyTooLong { max, actual } => {
                write!(f, "key length {actual} exceeds maximum {max}")
            }
            KvError::LockPoisoned => write!(f, "internal storage lock is poisoned"),
        }
    }
}

impl Error for KvError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BatchOp {
    Set { key: String, value: String },
    Delete { key: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MetricsSnapshot {
    pub reads: u64,
    pub writes: u64,
    pub deletes: u64,
    pub cas_succeeded: u64,
    pub cas_failed: u64,
}

pub trait KvEngine: Send + Sync {
    fn get(&self, key: &str) -> Result<Option<String>, KvError>;
    fn set(&self, key: String, value: String) -> Result<Option<String>, KvError>;
    fn delete(&self, key: &str) -> Result<Option<String>, KvError>;
    fn len(&self) -> Result<usize, KvError>;

    fn is_empty(&self) -> Result<bool, KvError> {
        Ok(self.len()? == 0)
    }

    fn keys_with_prefix(&self, prefix: &str) -> Result<Vec<String>, KvError>;

    fn compare_and_swap(
        &self,
        key: &str,
        expected: Option<&str>,
        new_value: Option<String>,
    ) -> Result<bool, KvError>;

    fn execute_batch(&self, ops: Vec<BatchOp>) -> Result<Vec<Option<String>>, KvError>;
}

#[derive(Debug, Default)]
struct StoreMetrics {
    reads: AtomicU64,
    writes: AtomicU64,
    deletes: AtomicU64,
    cas_succeeded: AtomicU64,
    cas_failed: AtomicU64,
}

#[derive(Debug, Clone, Default)]
pub struct InMemoryKvStore {
    data: Arc<RwLock<HashMap<String, String>>>,
    metrics: Arc<StoreMetrics>,
}

fn validate_key(key: &str) -> Result<(), KvError> {
    if key.is_empty() {
        return Err(KvError::EmptyKey);
    }
    if key.len() > MAX_KEY_LEN {
        return Err(KvError::KeyTooLong {
            max: MAX_KEY_LEN,
            actual: key.len(),
        });
    }
    Ok(())
}

impl InMemoryKvStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn metrics(&self) -> MetricsSnapshot {
        MetricsSnapshot {
            reads: self.metrics.reads.load(Ordering::Relaxed),
            writes: self.metrics.writes.load(Ordering::Relaxed),
            deletes: self.metrics.deletes.load(Ordering::Relaxed),
            cas_succeeded: self.metrics.cas_succeeded.load(Ordering::Relaxed),
            cas_failed: self.metrics.cas_failed.load(Ordering::Relaxed),
        }
    }
}

impl KvEngine for InMemoryKvStore {
    fn get(&self, key: &str) -> Result<Option<String>, KvError> {
        validate_key(key)?;
        let guard = self.data.read().map_err(|_| KvError::LockPoisoned)?;
        self.metrics.reads.fetch_add(1, Ordering::Relaxed);
        Ok(guard.get(key).cloned())
    }

    fn set(&self, key: String, value: String) -> Result<Option<String>, KvError> {
        validate_key(&key)?;
        let mut guard = self.data.write().map_err(|_| KvError::LockPoisoned)?;
        let prev = guard.insert(key, value);
        self.metrics.writes.fetch_add(1, Ordering::Relaxed);
        Ok(prev)
    }

    fn delete(&self, key: &str) -> Result<Option<String>, KvError> {
        validate_key(key)?;
        let mut guard = self.data.write().map_err(|_| KvError::LockPoisoned)?;
        let prev = guard.remove(key);
        self.metrics.deletes.fetch_add(1, Ordering::Relaxed);
        Ok(prev)
    }

    fn len(&self) -> Result<usize, KvError> {
        let guard = self.data.read().map_err(|_| KvError::LockPoisoned)?;
        Ok(guard.len())
    }

    fn keys_with_prefix(&self, prefix: &str) -> Result<Vec<String>, KvError> {
        let guard = self.data.read().map_err(|_| KvError::LockPoisoned)?;
        let mut matched: Vec<String> = guard
            .keys()
            .filter(|k| k.starts_with(prefix))
            .cloned()
            .collect();
        matched.sort();
        Ok(matched)
    }

    fn compare_and_swap(
        &self,
        key: &str,
        expected: Option<&str>,
        new_value: Option<String>,
    ) -> Result<bool, KvError> {
        validate_key(key)?;
        let mut guard = self.data.write().map_err(|_| KvError::LockPoisoned)?;
        if guard.get(key).map(String::as_str) == expected {
            match new_value {
                Some(v) => {
                    guard.insert(key.to_string(), v);
                }
                None => {
                    guard.remove(key);
                }
            }
            self.metrics.cas_succeeded.fetch_add(1, Ordering::Relaxed);
            Ok(true)
        } else {
            self.metrics.cas_failed.fetch_add(1, Ordering::Relaxed);
            Ok(false)
        }
    }

    fn execute_batch(&self, ops: Vec<BatchOp>) -> Result<Vec<Option<String>>, KvError> {
        // 阶段 1：先完整校验全部 key，确保失败时不产生部分写入
        for op in &ops {
            match op {
                BatchOp::Set { key, .. } | BatchOp::Delete { key } => validate_key(key)?,
            }
        }

        // 阶段 2：单次写锁内原子执行
        let mut guard = self.data.write().map_err(|_| KvError::LockPoisoned)?;
        let mut results = Vec::with_capacity(ops.len());
        let mut writes = 0u64;
        let mut deletes = 0u64;

        for op in ops {
            match op {
                BatchOp::Set { key, value } => {
                    results.push(guard.insert(key, value));
                    writes += 1;
                }
                BatchOp::Delete { key } => {
                    results.push(guard.remove(&key));
                    deletes += 1;
                }
            }
        }

        if writes > 0 {
            self.metrics.writes.fetch_add(writes, Ordering::Relaxed);
        }
        if deletes > 0 {
            self.metrics.deletes.fetch_add(deletes, Ordering::Relaxed);
        }
        Ok(results)
    }
}
