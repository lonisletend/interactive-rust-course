# 第 18 课：Tokio 运行时与并发编排（Tokio Runtime & Concurrency）

> 预计学习时长：55 分钟 ｜ Rust 2024 Edition ｜ 依赖：`tokio`

## 学习目标

1. 理解 Tokio 多线程工作窃取（Work-Stealing）运行时的核心调度模型，区分 **并发（Concurrency）** 与 **并行（Parallelism）**。
2. 明确何时用 `tokio::spawn`、何时必须用 `tokio::task::spawn_blocking`，彻底避开“阻塞工作线程导致全局饿死”的线上事故。
3. 熟练运用 `tokio::join!`、`tokio::try_join!`、`tokio::select!` 与 `tokio::time::timeout` 进行结构化并发编排、竞态（Racing）与超时控制。
4. 深入理解 **取消安全（Cancellation Safety）** 与 **严禁跨 `.await` 持有 `std::sync::MutexGuard`** 两大异步工程铁律。

---

## 跨语言心智模型对照

| 概念 | Go (`runtime`) | JS (`Promise`) / Python (`asyncio`) | Rust (`tokio`) |
| :--- | :--- | :--- | :--- |
| 启动后台任务 | `go fn()`（默认无 JoinHandle，需 `WaitGroup`） | `Promise` / `asyncio.create_task()` | **`tokio::spawn(fut)`**，返回 `JoinHandle<T>`，要求 `Future: Send + 'static` |
| 并发等待全部 | `errgroup.Group` / `sync.WaitGroup` | `Promise.all` / `asyncio.gather` | **`tokio::join!`** / **`tokio::try_join!`**（同任务内并发，无需 `Send`/`'static`） |
| 竞态多路复用 | `select { case ... }` | `Promise.race` / `asyncio.wait(FIRST_COMPLETED)` | **`tokio::select!`**（先完成者胜出，其余分支被 Drop 取消） |
| CPU / 阻塞 I/O | Go runtime 检测系统调用并解绑 M/P | Node `worker_threads` / Python `to_thread` | **`tokio::task::spawn_blocking`** 卸载到专用阻塞线程池 |

---

## 核心概念精讲

### 1. Tokio 运行时与协作式调度

`#[tokio::main]` 本质上是一个宏，它会创建多线程工作窃取运行时（`Builder::new_multi_thread().enable_all().build()`）并调用 `rt.block_on(...)`。

- **协作式调度（Cooperative Scheduling）**：Tokio 的工作线程数量通常等于 CPU 核数。一个异步任务只有在遇到 `.await` 返回 `Poll::Pending`（或消耗完 Tokio 内部协作预算 `coop`）时，才会把工作线程让给其他任务。
- **`tokio::spawn` 的两大硬约束**：
  1. **`'static`**：新任务可能在当前函数返回后继续运行，不能借用当前栈上的局部变量（请传递拥有所有权的数据或 `Arc<T>`）。
  2. **`Send`**：工作窃取调度器可能把挂起的任务从线程 A 偷到线程 B 继续 `poll`，因此任务及其跨越 `.await` 存活的所有局部变量都必须实现 `Send`！

### 2. `tokio::spawn` vs `tokio::task::spawn_blocking`

| 场景 | 推荐 API | 原因 |
| :--- | :--- | :--- |
| 网络请求、异步定时、异步通道 | `tokio::spawn` | 非阻塞异步 I/O，单线程可承载数万连接 |
| 同步文件 I/O、密码哈希、压缩/加密、CPU 密集循环 | `tokio::task::spawn_blocking` | 卸载到独立阻塞线程池，不饿死 Tokio 核心 I/O 线程 |
| 超重纯计算（毫秒~秒级并行数据计算） | `rayon` + `oneshot` 通道 | 专用固定核数计算池，避免阻塞池膨胀 |

> **黄金法则**：在异步任务的两个 `.await` 之间，同步执行时间不应超过 **10–100 微秒**；绝不要在异步代码中直接调用 `std::thread::sleep`！

### 3. 并发编排三板斧：`join!`、`select!` 与 `timeout`

1. **`tokio::join!(f1, f2)`**：在同一任务上同时轮询多个 Future，等待**全部完成**并返回元组 `(r1, r2)`。因为不跨线程迁移，甚至不需要 `Send + 'static`！如果每个分支返回 `Result`，可用 `tokio::try_join!` 在首个出错时短路取消其余分支。
2. **`tokio::select! { ... }`**：同时等待多个异步分支，**谁先完成就执行谁的处理块，并自动 Drop（取消）其余所有未完成的分支**。
   - 当你在循环中反复 `select!` 同一个尚未完成的 Future 时，需要用 `tokio::pin!(fut);` 并传入 `&mut fut`，防止每次迭代重建或移动它。
3. **`tokio::time::timeout(dur, fut)`**：等价于把 `fut` 与 `sleep(dur)` 放进 `select!`，超时返回 `Err(Elapsed)` 并自动取消 `fut`。

### 4. 取消安全（Cancellation Safety）

因为 `tokio::select!` 和 `timeout` 在其他分支获胜时会**直接 Drop 失败分支的 Future**，你必须时刻追问：“如果这个 Future 在中途被 Drop，会丢失已读取的数据或破坏状态吗？”

- **取消安全（可放心放进循环 `select!`）**：
  - `tokio::sync::mpsc::Receiver::recv`
  - `tokio::net::TcpListener::accept`
  - `tokio::sync::watch::Receiver::changed`
  - `tokio::sync::oneshot::Receiver`（本身被取消不会丢消息，但注意只能消费一次）
- **非取消安全（小心数据丢失！）**：
  - `AsyncBufReadExt::read_line` / `AsyncReadExt::read_exact`：若已读入半行但尚未遇到 `\n` 时被取消，已读字节会随内部状态一起丢失！
  - `AsyncWriteExt::write_all`：若只写了前半段数据就被取消，对端会收到半截损坏帧。
  - **解法**：将非取消安全的 Future 放到循环外部 `tokio::pin!`，或在循环中保留缓冲状态（如改用 `tokio::io::AsyncReadExt::read_buf`）。

---

## 常见坑点速查

1. **跨 `.await` 持有 `std::sync::MutexGuard`**：
   - `MutexGuard` 是 `!Send` 的，在 `tokio::spawn` 中跨 `.await` 持有会直接触发编译错误 `future cannot be sent between threads safely`！
   - 更危险的是在单线程或同线程并发中导致**死锁**（任务 A 拿着同步锁让出线程，同一线程上的任务 B 尝试加锁被永久阻塞）。
   - **正确做法**：① 锁内只做极短同步读写，用 `{ let mut g = lock.lock().unwrap(); ... }` 花括号在 `.await` 之前释放锁（绝大多数情况首选！）；② 确实需要跨 `.await` 持锁时才使用 `tokio::sync::Mutex`。
2. **忘记 `tokio::spawn` 的 `JoinHandle`**：丢弃 `JoinHandle` **不会**取消后台任务（它会 detach 继续运行），但你也会丢失它的返回值与 panic 信息；需要取消时请调用 `handle.abort()`。
3. **在 `select!` 中误用 `sleep` 导致每次循环重置定时器**：把 `let sleep = tokio::time::sleep(dur); tokio::pin!(sleep);` 放到 `loop` 外面，再在 `select!` 里等待 `&mut sleep`。

---

## 动手体验示例

```bash
cargo run --manifest-path curriculum/18-tokio-runtime/examples/Cargo.toml
```

体验 `tokio::join!` 并发提速、`tokio::spawn` 与 `spawn_blocking` 分工、`tokio::select!` 竞态取消以及 `tokio::time::timeout` 超时保护。

## 延伸参考

- [Tokio 官方教程 - Spawning & Select](https://tokio.rs/tokio/tutorial/spawning)
- [Tokio 文档 - Bridging with sync code (`spawn_blocking`)](https://tokio.rs/tokio/topics/bridging)
- [Alice Ryhl - Async: What is blocking?](https://ryhl.io/blog/async-what-is-blocking/)
