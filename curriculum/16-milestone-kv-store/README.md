# 第 16 课：【里程碑实战 2】多线程内存 KV 存储引擎（Concurrent In-Memory KV Store）

> 预计学习时长：60 分钟 ｜ Rust 2024 Edition ｜ 依赖：纯标准库

## 学习目标

本课是**阶段三综合实战**，把智能指针（`Arc`）、多线程并发与 `Send`/`Sync`、读写锁（`RwLock`）、无锁原子指标（`AtomicU64`），以及阶段二的 Trait 多态、自定义错误与集合操作融会贯通，构建一个工业级风格的并发内存键值存储引擎：

1. 设计面向扩展、满足对象安全（`dyn`-compatible）的线程安全存储 Trait：`pub trait KvEngine: Send + Sync`。
2. 编写结构化错误类型 `KvError` 并实现标准库 `std::fmt::Display` 与 `std::error::Error`。
3. 基于 **`Arc<RwLock<HashMap<String, String>>>`** 实现廉价克隆句柄（`Clone` 共享底层数据）、多读并发、单写独占的 `InMemoryKvStore`。
4. 在单次写锁内实现工业级并发原语：**原子 CAS（`compare_and_swap`）** 与 **全有或全无的原子批处理（`execute_batch`）**，并用 `AtomicU64` 记录无锁监控指标。
5. 掌握**确定性并发测试技巧**：用 `std::sync::Barrier` 制造真实高并发争抢，彻底告别脆弱的 `thread::sleep`。

---

## 跨语言心智模型对照

| 架构模块 | C++ | Go | Java | Rust (2024) |
| :--- | :--- | :--- | :--- | :--- |
| 存储接口抽象 | 虚基类 `class KvEngine` | `type KvEngine interface` | `interface KvEngine` | **`trait KvEngine: Send + Sync`**（支持静态泛型分发与 `Arc<dyn KvEngine>` 动态分发） |
| 并发共享句柄 | `std::shared_ptr<Store>` | 指针 `*Store`（GC 回收） | 对象引用（GC 回收） | `struct InMemoryKvStore` 内含 `Arc<...>`，实现 `Clone` 即为廉价共享句柄 |
| 读写并发控制 | `std::shared_mutex` + `unordered_map` | `sync.RWMutex` + `map` | `ReentrantReadWriteLock` + `HashMap` | **`RwLock<HashMap<String, String>>`**（锁与数据绑定，编译期杜绝漏锁） |
| 并发压力测试 | `std::barrier` + 线程循环 | `sync.WaitGroup` + `-race` | `CyclicBarrier` / `CountDownLatch` | **`std::sync::Barrier`** 同步起跑线 + 确定性不变量断言（零 `sleep`） |

---

## 核心架构与设计精讲

### 1. 为什么 `KvEngine` 要求 `: Send + Sync` 且方法全用 `&self`？

```rust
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
```

注意两个至关重要的工程决策：
1. **所有写方法都接收 `&self` 而非 `&mut self`**：这是**内部可变性（Interior Mutability）**在并发服务中的标准体现。如果 `set` 需要 `&mut self`，调用方就无法在多线程间通过 `Arc<dyn KvEngine>` 或克隆句柄并发写入。把 `RwLock` 封装在结构体内部后，外部只需持有共享引用即可安全并发读写。
2. **对象安全（`dyn`-compatible）**：所有方法均无泛型参数且不返回 `Self`，这意味着上层业务代码既可以用静态分发（`fn handle<E: KvEngine>(store: &E)`），也可以用动态分发（`Arc<dyn KvEngine>`），未来无缝替换为磁盘引擎或分片引擎。

### 2. 原子 CAS（`compare_and_swap`）与乐观并发控制

单纯的 `get` + `set` 组合无法安全实现并发递增（典型丢失更新 Bug）。通过提供单次写锁保护的 `compare_and_swap(key, expected, new_value)`，调用方可以实现无外部大锁的**乐观并发更新循环**：
```rust
loop {
    let current = store.get("counter")?;
    let next = current
        .as_deref()
        .map_or(1, |s| s.parse::<u64>().unwrap() + 1)
        .to_string();
    if store.compare_and_swap("counter", current.as_deref(), Some(next))? {
        break; // CAS 命中，原子更新成功！
    }
    // 若被其他线程抢先修改，CAS 返回 Ok(false)，直接重试
}
```

### 3. 全有或全无的原子批处理（`execute_batch`）

批量写入如果边校验边写入，遇到第 3 条非法 key 时前 2 条就已经污染了状态。正确的事务风格做法是**两阶段（Validate-Then-Apply）**：
1. **先完整校验**：遍历所有 `BatchOp`，逐个校验 key 合法性（非空且长度不超过 `MAX_KEY_LEN`）；若任一操作非法，立即返回 `Err(...)`，**原存储纹丝不动**。
2. **单次持写锁顺序执行**：校验全部通过后获取一次 `RwLock::write()`，连续执行整批写入/删除并记录指标，其他并发读者/写者绝不会看到执行到一半的中间态。

### 4. 用 `Barrier` 写出零 `sleep`、永不 Flaky 的并发测试

在并发测试里用 `thread::sleep(Duration::from_millis(50))` 等待其他线程“大概跑完”是工程大忌——在 CI 机器负载波动时极易随机失败。正确做法是：
- 用 `Arc<Barrier>` 让所有工作线程同时在起跑线齐步出发，最大化制造真实锁争抢与 CAS 冲突；
- 用 `JoinHandle::join()` 确定性等待全部线程结束；
- 校验数学上严格成立的不变量（例如 8 个线程各自 CAS 递增 100 次后，最终值**必然严格等于 800**，且 `cas_succeeded == 800`）。

---

## 常见坑点速查

1. **`RwLock` 读锁升级写锁死锁**：同一线程在持有 `read()` 守卫时直接调用 `write()` 会**永久死锁**！例如 `compare_and_swap` 必须直接获取一次 `write()` 守卫并在同一写锁内完成读取比对和修改。
2. **`keys_with_prefix("")` 被误判为 `EmptyKey`**：空键名不允许写入/读取/删除，但**空前缀 `""`** 是合法查询条件，语义为“匹配全部键”。且 `HashMap` 遍历顺序是随机的，必须 `.sort()` 后返回确定有序结果。
3. **`execute_batch` 边执行边校验破坏原子性**：务必把整批 key 校验放在任何写操作之前，保证失败时零副作用。
4. **统计指标放进 `RwLock` 拖慢并发读**：如果把 `reads` 计数也放进 `RwLock` 保护的数据结构里，每次 `get()` 都不得不拿写锁，读写锁就彻底退化成了互斥锁！把监控指标拆到独立的 `AtomicU64`（`Ordering::Relaxed`）才能让读路径真正并发无阻。

---

## 动手体验示例

```bash
cargo run --manifest-path curriculum/16-milestone-kv-store/examples/Cargo.toml
```

观看一个精简版多线程 KV 引擎如何在 4 个线程间通过 `Barrier` 同步起跑、用 CAS 乐观锁无丢失递增计数器，并输出无锁原子统计快照。

## 延伸参考

- [PingCAP Talent Plan - Building a Key-Value Store in Rust (PNA Rust)](https://github.com/pingcap/talent-plan/tree/master/courses/rust)
- [Rust 标准库文档 - `std::sync::RwLock`](https://doc.rust-lang.org/std/sync/struct.RwLock.html)
- [Rust 标准库文档 - `std::sync::Barrier`](https://doc.rust-lang.org/std/sync/struct.Barrier.html)
