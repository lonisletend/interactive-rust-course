//! 第 16 课里程碑实战：多线程内存 KV 存储引擎
//!
//! 需求说明：
//! 1. 键名校验规则：
//!    - 空字符串 `""` 返回 `Err(KvError::EmptyKey)`
//!    - 字节长度超过 `MAX_KEY_LEN`（256）返回 `Err(KvError::KeyTooLong { max: MAX_KEY_LEN, actual })`
//!    - 注意：`keys_with_prefix(prefix)` 中的 `prefix` 允许为空字符串 `""`（表示匹配全部键）。
//! 2. 实现 `InMemoryKvStore`：
//!    - 内部使用 `Arc<RwLock<HashMap<String, String>>>` 存数据，`Arc<StoreMetrics>`（基于 `AtomicU64`）记无锁指标。
//!    - `Clone` 廉价共享同一底层存储与指标（供多线程并发持有）。
//!    - 锁中毒时返回 `Err(KvError::LockPoisoned)`（切勿直接 `.unwrap()` panic）。
//! 3. 为 `InMemoryKvStore` 实现 `KvEngine` Trait：
//!    - `get`：校验 key，读锁查询，递增 `reads` 指标。
//!    - `set`：校验 key，写锁写入并返回旧值，递增 `writes` 指标。
//!    - `delete`：校验 key，写锁删除并返回被删旧值，递增 `deletes` 指标。
//!    - `len`：读锁返回键数量。
//!    - `keys_with_prefix`：读锁筛选所有以 `prefix` 开头的键，**按字典序排序**后返回。
//!    - `compare_and_swap`：校验 key，单次写锁内比对当前值是否等于 `expected`；
//!      - 相等时：`new_value` 为 `Some(v)` 则写入，为 `None` 则删除，递增 `cas_succeeded` 并返回 `Ok(true)`；
//!      - 不相等时：不修改存储，递增 `cas_failed` 并返回 `Ok(false)`。
//!    - `execute_batch`：两阶段原子批处理：
//!      - 阶段 1：先校验 `ops` 中所有 key 的合法性；若有任何非法 key，立即返回 `Err(...)` 且**不对存储做任何修改**。
//!      - 阶段 2：单次写锁内按顺序执行全部 `Set` / `Delete`，返回每条操作对应的旧值 `Vec<Option<String>>`，并相应递增 `writes` / `deletes`。

use std::collections::HashMap;
use std::error::Error;
use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, RwLock};

/// 允许的最大键字节长度
pub const MAX_KEY_LEN: usize = 256;

/// KV 存储引擎统一错误类型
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

/// 原子批量操作指令
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BatchOp {
    Set { key: String, value: String },
    Delete { key: String },
}

/// 存储引擎无锁指标快照
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MetricsSnapshot {
    pub reads: u64,
    pub writes: u64,
    pub deletes: u64,
    pub cas_succeeded: u64,
    pub cas_failed: u64,
}

/// 线程安全、对象安全（dyn-compatible）的 KV 存储引擎抽象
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

/// 基于 `Arc<RwLock<HashMap<String, String>>>` 的并发内存 KV 存储实现
#[derive(Debug, Clone, Default)]
pub struct InMemoryKvStore {
    data: Arc<RwLock<HashMap<String, String>>>,
    metrics: Arc<StoreMetrics>,
}

impl InMemoryKvStore {
    /// 创建一个新的并发内存 KV 存储实例
    pub fn new() -> Self {
        Self::default()
    }

    /// 获取当前无锁操作指标快照
    pub fn metrics(&self) -> MetricsSnapshot {
        let _ = (
            &self.data,
            &self.metrics.reads,
            &self.metrics.writes,
            &self.metrics.deletes,
            &self.metrics.cas_succeeded,
            &self.metrics.cas_failed,
            Ordering::Relaxed,
        );
        todo!("读取各项 AtomicU64 计数并返回 MetricsSnapshot")
    }
}

impl KvEngine for InMemoryKvStore {
    fn get(&self, key: &str) -> Result<Option<String>, KvError> {
        let _ = (self, key);
        todo!("校验 key，获取读锁查询并递增 reads")
    }

    fn set(&self, key: String, value: String) -> Result<Option<String>, KvError> {
        let _ = (self, key, value);
        todo!("校验 key，获取写锁插入并返回旧值，递增 writes")
    }

    fn delete(&self, key: &str) -> Result<Option<String>, KvError> {
        let _ = (self, key);
        todo!("校验 key，获取写锁删除并返回旧值，递增 deletes")
    }

    fn len(&self) -> Result<usize, KvError> {
        let _ = self;
        todo!("获取读锁并返回当前键数量")
    }

    fn keys_with_prefix(&self, prefix: &str) -> Result<Vec<String>, KvError> {
        let _ = (self, prefix);
        todo!("获取读锁筛选匹配 prefix 的键并按字典序排序返回")
    }

    fn compare_and_swap(
        &self,
        key: &str,
        expected: Option<&str>,
        new_value: Option<String>,
    ) -> Result<bool, KvError> {
        let _ = (self, key, expected, new_value);
        todo!("校验 key，单次写锁内完成原子 CAS 并更新 cas_succeeded/cas_failed")
    }

    fn execute_batch(&self, ops: Vec<BatchOp>) -> Result<Vec<Option<String>>, KvError> {
        let _ = (self, ops);
        todo!("先校验全部 key，再在单次写锁内原子执行整批操作")
    }
}
