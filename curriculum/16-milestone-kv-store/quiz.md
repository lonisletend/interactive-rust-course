# 第 16 课概念微测验（供 Skill 交互提问使用，严禁提前展示参考解析）

## 题 1：为什么不能在 `compare_and_swap` 里先拿读锁检查、再升级为写锁？

假设有人为了“读多写少优化”，把 `compare_and_swap` 写成先 `let r = self.data.read()?;` 发现相等后再 `let mut w = self.data.write()?;`，这里隐藏着哪两个致命问题？

> 参考解析：
> 1. **直接死锁**：在 `r` 尚未释放的情况下，同一线程请求 `write()` 会永远等待自己释放读锁，立刻死锁！
> 2. **即使先 `drop(r)` 再 `write()`，也会破坏原子性（TOCTOU 竞态）**：在释放读锁和获取写锁之间的微小窗口里，另一个线程可能已经修改了该 key，导致 CAS 写入覆盖掉别人的新值！因此 CAS 必须在**单次写锁**内完成“比对 + 修改”。

---

## 题 2：为什么把 `reads` 指标做成独立的 `AtomicU64`，而不是放进 `RwLock` 结构体里？

如果把 `struct Inner { map: HashMap<String, String>, reads: u64 }` 整体放进一把 `RwLock<Inner>`，调用 `get()` 时会发生什么？

> 参考解析：
> 因为 `get()` 需要递增 `reads`，如果 `reads` 在 `RwLock` 内部，那么 `get()` 就必须申请**写锁**（`self.inner.write()`）才能修改 `reads`，这会导致所有并发读彼此互斥，**`RwLock` 彻底退化为普通 `Mutex`**，多读并行优势荡然无存。把计数器独立为 `AtomicU64` 后，`get()` 只需拿读锁并做一次无锁 `fetch_add(1, Ordering::Relaxed)`。

---

## 题 3：为什么 `InMemoryKvStore` 的 `get` 返回 `Option<String>` 而不是 `Option<&str>`？

为什么并发 KV 存储的 `get(&self, key: &str)` 不能直接返回借用自内部 `HashMap` 的 `Option<&str>`？

> 参考解析：
> 因为底层 `HashMap` 被包裹在 `RwLock` 中，指向其内部元素的引用 `&str` 的生命周期不能超过 `RwLockReadGuard` 的生命周期！一旦 `get()` 返回并释放了读锁，其他线程随时可能调用 `set`/`delete` 触发 `HashMap` 扩容重分配，若外面还握着 `&str` 就会变成悬垂指针。
> 常见解法有三种：
> 1. 克隆返回值 `Option<String>`（最通用，本课采用）；
> 2. 存 `Arc<str>`，返回廉价克隆的 `Option<Arc<str>>`（大 value 高频读时的经典零拷贝优化！）；
> 3. 接受闭包 `fn get_with<R>(&self, key: &str, f: impl FnOnce(Option<&str>) -> R) -> Result<R, KvError>` 在读锁内就地消费引用。

---

## 题 4：如果要突破单把 `RwLock` 的写吞吐瓶颈，下一步架构演进是什么？

本课的 `InMemoryKvStore` 用一把全局 `RwLock<HashMap<...>>` 保护全部 key，在 32 核高并发写场景下锁竞争会很激烈。在不改变 `KvEngine` Trait 签名的前提下，最经典的优化架构是什么？

> 参考解析：
> **分片锁（Sharded Lock / Striped RwLock）**（也是知名 crate `dashmap` 的核心原理）：
> 内部维护一个固定长度数组（如 64 个分片）：`shards: Vec<RwLock<HashMap<String, String>>>`。
> 每次操作先对 `key` 计算哈希 `hash(key) % shards.len()`，只锁对应单个分片！不同分片的写操作可完全并行。
> 注意：`execute_batch` 跨多个分片时，为防止 AB-BA 死锁，必须先将涉及的分片索引**去重并按升序排序**，再按统一顺序依次加写锁！
