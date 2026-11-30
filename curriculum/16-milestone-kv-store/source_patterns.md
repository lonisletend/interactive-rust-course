# 第 16 课真实项目源码精读指南

## 检索目标（用于关联的本地 Rust 仓库）

在关联仓库中寻找“并发状态封装 + Trait 抽象 + 确定性并发测试”的工程代码：
1. 带有 `: Send + Sync` 约束的核心服务或存储 Trait（如 `Storage`、`Store`、`Cache`、`Backend`）。
2. 内部封装 `Arc<RwLock<...>>` 并实现 `Clone` 作为并发共享句柄的结构体。
3. 测试目录中使用 `std::sync::Barrier` 编写的多线程压力测试。

## 推荐 `rg` 检索模式

```bash
rg -n "pub trait .*:.*Send \+ Sync" --type rust
rg -n "Arc<RwLock<" --type rust
rg -n "Barrier::new\(" --type rust
```

## 黑盒降噪提示

- 如果真实项目中看到了 `async fn` 版本的存储 Trait 或 `tokio::sync::RwLock`，记住同步与异步的核心分水岭（跨 `.await` 不能持标准库锁），阶段四（第 17–20 课）将正式进入异步并发世界。
- 若看到 `parking_lot::RwLock` 或 `DashMap`，可把它们直接类比为本课 `RwLock<HashMap>` 的高性能/分片演进版。

## 兜底赏析片段（未关联仓库或无匹配时使用）

**来源：分片并发 KV（Sharded RwLock）防死锁批量加锁核心片段**

```rust
use std::collections::HashMap;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::sync::RwLock;

/// 分片并发存储示意：将热点键分散到 N 个独立 RwLock，降低写锁竞争。
pub struct ShardedMap<const N: usize> {
    shards: [RwLock<HashMap<String, String>>; N],
}

impl<const N: usize> ShardedMap<N> {
    pub fn new() -> Self {
        Self {
            shards: std::array::from_fn(|_| RwLock::new(HashMap::new())),
        }
    }

    fn shard_index(&self, key: &str) -> usize {
        let mut hasher = DefaultHasher::new();
        key.hash(&mut hasher);
        (hasher.finish() as usize) % N
    }

    pub fn get(&self, key: &str) -> Option<String> {
        let idx = self.shard_index(key);
        self.shards[idx].read().ok()?.get(key).cloned()
    }

    /// 跨两个键的原子交换：必须按分片下标升序加锁，彻底消灭 AB-BA 死锁！
    pub fn swap_values(&self, key_a: &str, key_b: &str) {
        let idx_a = self.shard_index(key_a);
        let idx_b = self.shard_index(key_b);
        if idx_a == idx_b {
            let mut g = self.shards[idx_a].write().expect("lock poisoned");
            let a = g.remove(key_a);
            let b = g.remove(key_b);
            if let Some(v) = b {
                g.insert(key_a.to_string(), v);
            }
            if let Some(v) = a {
                g.insert(key_b.to_string(), v);
            }
        } else {
            let (first, second) = if idx_a < idx_b {
                (idx_a, idx_b)
            } else {
                (idx_b, idx_a)
            };
            // 全局一致的加锁顺序：永远先锁下标小的分片，再锁下标大的分片
            let mut g1 = self.shards[first].write().expect("lock poisoned");
            let mut g2 = self.shards[second].write().expect("lock poisoned");
            let (ga, gb) = if idx_a < idx_b {
                (&mut g1, &mut g2)
            } else {
                (&mut g2, &mut g1)
            };
            let a = ga.remove(key_a);
            let b = gb.remove(key_b);
            if let Some(v) = b {
                ga.insert(key_a.to_string(), v);
            }
            if let Some(v) = a {
                gb.insert(key_b.to_string(), v);
            }
        }
    }
}
```

**解读要点**：
- **`std::array::from_fn` + Const Generics（`<const N: usize>`）**：无需 `Copy` 约束即可优雅初始化固定大小 `RwLock` 数组。
- **固定全局加锁顺序（Lock Ordering）**：当操作跨越两个不同分片时，严格按 `first < second` 加锁，从数学上消除循环等待（Deadlock）的可能性；当两个键恰好哈希到同一分片（`idx_a == idx_b`）时单独处理，避免同线程重入死锁。
