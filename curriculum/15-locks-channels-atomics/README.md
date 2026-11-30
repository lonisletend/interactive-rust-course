# 第 15 课：共享状态、通道与原子操作（Mutex, RwLock, Channels & Atomics）

> 预计学习时长：55 分钟 ｜ Rust 2024 Edition ｜ 依赖：纯标准库

## 学习目标

1. 理解 Rust `Mutex<T>` 与 C++/Go/Java 互斥锁的根本差异：**锁包裹数据（Data），而不是包裹代码段（Code）**，彻底杜绝“忘记加锁就读共享变量”。
2. 掌握 `Arc<Mutex<T>>` 与 `Arc<RwLock<T>>` 的多线程共享可变模式、RAII 守卫提前释放（缩短临界区）与锁中毒（Lock Poisoning）处理。
3. 掌握标准库消息传递通道 `std::sync::mpsc`（`channel` 与带背压的 `sync_channel`），以及通过 `drop(tx)` 实现优雅关闭的标准范式。
4. 入门无锁并发原语 `std::sync::atomic`（`AtomicUsize` / `AtomicU64` / `AtomicBool`），建立对三种常用内存序（`Relaxed`、`Acquire`/`Release`、`SeqCst`）的清晰直觉。

---

## 跨语言心智模型对照

| 概念 | C++ | Go | Java | Rust (2024) |
| :--- | :--- | :--- | :--- | :--- |
| 互斥锁设计 | `std::mutex` 与数据分离（易忘锁） | `sync.Mutex` 与数据分离 | `synchronized` / `ReentrantLock` | **`Mutex<T>` 包裹数据**：不调用 `.lock()` 根本拿不到内部 `T` 的引用！ |
| 锁释放时机 | `std::lock_guard`（RAII） | `defer mu.Unlock()` | `try / finally { unlock() }` | **`MutexGuard<'_, T>`（RAII）**：离开作用域自动解锁，也可显式 `drop(guard)` |
| 读写锁 | `std::shared_mutex` | `sync.RWMutex` | `ReentrantReadWriteLock` | **`RwLock<T>`**：多读共享（`&T`）或单写独占（`&mut T`） |
| 消息通道 | 无标准库通道 | `chan T`（多对多，需显式 `close(ch)`） | `BlockingQueue` | **`std::sync::mpsc`**（多发单收）：**所有 `Sender` 被 drop 时自动关闭** |
| 原子操作 | `std::atomic<T>`（同一套 C++20 内存模型） | `sync/atomic`（默认强序） | `AtomicLong` / `AtomicBoolean` | **`std::sync::atomic::Atomic*`**：直接沿用 C++20 内存模型，显式指定 `Ordering` |

---

## 核心概念精讲

### 1. `Mutex<T>`：数据驱动的互斥与锁中毒（Poisoning）

在 C++/Go 里，锁和被保护的变量是分开声明的；在 Rust 里，`Mutex<T>` 直接**拥有** `T`：
```rust
let counter = Arc::new(Mutex::new(0u64));
{
    let mut guard = counter.lock().expect("mutex poisoned");
    *guard += 1;
} // guard 在此处自动 Drop 并释放锁
```
- **为什么 `.lock()` 返回 `Result<MutexGuard<'_, T>, PoisonError<...>>`？**
  如果某个线程在持有锁期间发生 **panic**，被锁保护的数据可能处于修改到一半的不一致状态。Rust 会将这把锁标记为“中毒（Poisoned）”，提醒后续线程注意风险：
  - 通常业务代码用 `.expect("...")`（或向上返回错误）；
  - 如果你确定数据结构在 panic 后仍可恢复，可调用 `.unwrap_or_else(|e| e.into_inner())` 取回内部数据。
- **`RwLock<T>` 适用场景**：读多写少（如配置表、路由缓存、内存索引）。注意：如果读操作极其短暂（几纳秒），普通 `Mutex` 往往比 `RwLock` 更快且无写饥饿风险；读写锁适合读临界区较长或读占比极高的场景。

### 2. 缩短临界区：警惕 `if let` / `while let` 中的临时锁延长！

这是一个极容易踩的经典并发坑：
```rust
// ❌ 危险写法：guard 作为临时值在整个 while 循环体执行期间一直被持有！
// while let Ok(job) = receiver.lock().unwrap().recv() {
//     heavy_compute(job); // 持锁计算，其他工作线程彻底串行化！
// }

// ✅ 正确写法：用独立语句/代码块立即释放 MutexGuard，再执行耗时计算
loop {
    let job = {
        let guard = receiver.lock().expect("lock poisoned");
        guard.recv()
    }; // 锁在此处立刻释放！
    match job {
        Ok(job) => heavy_compute(job),
        Err(_) => break,
    }
}
```

### 3. `std::sync::mpsc`：通过所有权实现优雅关闭

Go 语言的 `close(ch)` 需要手动管理，关闭已关闭的 channel 还会 panic。Rust 的 `mpsc` 利用所有权（RAII）自然解决了这一问题：
- `mpsc::channel()`：无界异步通道，`send` 不阻塞（注意生产者过快时可能内存增长）。
- `mpsc::sync_channel(bound)`：有界同步通道，缓冲区满时 `send` 阻塞，提供天然**背压（Backpressure）**。
- **优雅关闭铁律**：`Receiver` 会在**所有 `Sender`（包括原始 `tx` 和所有 `tx.clone()`）全部被 drop 后**，自动感知通道关闭（`recv()` 返回 `Err(RecvError)`，`for msg in rx` 循环自然结束）。

### 4. 原子类型与内存序（Memory Ordering）入门

当共享状态只是一个布尔标志、计数器或无锁状态位时，`AtomicBool` / `AtomicU64` / `AtomicUsize` 可以完全避开内核锁切换，直接映射到 CPU 原子指令：
- **`Ordering::Relaxed`**：只保证**该单个原子变量自身的原子性与修改顺序**，不对周围其他内存读写做同步约束。
  - **适用**：独立统计计数器（如请求总数、错误数 `fetch_add(1, Ordering::Relaxed)`）。
- **`Ordering::Release`（写）+ `Ordering::Acquire`（读）**：建立跨线程的 **Happens-Before** 同步关系——线程 A 在 `Release` 存储之前的所有普通内存写入，对线程 B 在 `Acquire` 加载观察到该值之后**全部可见**。
  - **适用**：标志位发布（如 `READY.store(true, Release)` / `while !READY.load(Acquire)`）、锁的获取与释放、一次性状态切换（`compare_exchange(..., AcqRel, Acquire)`）。
- **`Ordering::SeqCst`（顺序一致性）**：最严格的内存序，所有线程看到全局一致的单一总顺序。性能开销略高于 Acquire/Release，但如果你不确定该选哪个，先用 `SeqCst` 绝不会出错！

---

## 常见坑点速查

1. **忘记 `drop(tx)` 导致 `for msg in rx` 永久死锁**：把 `tx.clone()` 分发给多个子线程后，如果主线程手里还握着最初的 `tx` 没 drop，即使所有子线程都结束了，`rx` 依然认为“还有存活的发送端”，永远阻塞！
2. **同一线程重入 `Mutex::lock()` 死锁**：Rust 的 `std::sync::Mutex` 是**不可重入（Non-reentrant）**的！同一线程在未释放第一个 `MutexGuard` 前再次 `.lock()` 同一把锁会永久死锁。
3. **跨线程多把锁加锁顺序不一致**：线程 A 先锁 `m1` 再锁 `m2`，线程 B 先锁 `m2` 再锁 `m1` 会导致经典 AB-BA 死锁。固定全局加锁顺序，或合并到同一把锁保护的结构体内。
4. **用 `load` + `store` 替代原子 CAS（竞态 Bug）**：先 `if !flag.load(...) { flag.store(true, ...); }` 在多线程下会让多个线程同时进入分支！必须使用原子的 `compare_exchange` 或 `swap`。

---

## 动手体验示例

```bash
cargo run --manifest-path curriculum/15-locks-channels-atomics/examples/Cargo.toml
```

观察 `Arc<Mutex<T>>` 并发累加、`RwLock` 多读单写、`mpsc::sync_channel` 背压与优雅关闭，以及 `AtomicUsize` / `AtomicBool` 的 `Release`/`Acquire` 跨线程可见性。

## 延伸参考

- [The Rust Programming Language - Ch.16.2 Message Passing & Ch.16.3 Shared-State Concurrency](https://doc.rust-lang.org/stable/book/ch16-02-message-passing.html)
- [Rust Atomics and Locks (Mara Bos) - Chapter 2 & 3](https://marabos.nl/atomics/)
- [Rust 标准库文档 - `std::sync::atomic::Ordering`](https://doc.rust-lang.org/std/sync/atomic/enum.Ordering.html)
