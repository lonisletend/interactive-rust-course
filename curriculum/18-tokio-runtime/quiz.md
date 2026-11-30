# 第 18 课概念微测验（供 Skill 交互提问使用，严禁提前展示参考解析）

## 题 1：为什么不能跨 `.await` 持有 `std::sync::MutexGuard`？

下面代码无法编译（且在逻辑上极其危险），请指出编译失败的直接原因，并给出两种修复方案（说明哪一种更常用）：

```rust
use std::sync::{Arc, Mutex};
use std::time::Duration;

async fn increment_and_wait(counter: Arc<Mutex<u64>>) {
    let mut guard = counter.lock().unwrap();
    *guard += 1;
    tokio::time::sleep(Duration::from_millis(10)).await;
    println!("counter = {}", *guard);
}
```

当使用 `tokio::spawn(increment_and_wait(counter))` 启动时会报错。为什么？

> 参考解析：
> 1. **编译原因**：`std::sync::MutexGuard` 没有实现 `Send`（操作系统互斥锁要求加锁与解锁发生在同一线程）。而 `guard` 跨越了 `.await` 存活，导致整个 `async fn` 状态机变成了 `!Send`，无法满足 `tokio::spawn` 对 `Future: Send` 的约束。
> 2. **运行时风险**：即使在单线程运行时绕过 `Send` 检查，任务 A 持有同步锁挂起后，同工作线程上的任务 B 再次 `.lock()` 会直接阻塞整个 OS 线程，导致任务 A 永远没机会恢复解锁——发生**死锁**。
> 3. **修复方案**：
>    - **首选方案（缩小临界区）**：用作用域块在 `.await` 之前释放 `std::sync::MutexGuard`：
>      `let val = { let mut g = counter.lock().unwrap(); *g += 1; *g };` 然后再 `.await`。
>    - **备选方案**：只有当临界区本身确实必须包含异步 I/O 时，才改用 `tokio::sync::Mutex`。

---

## 题 2：`tokio::join!` 与 `tokio::spawn` 的本质区别

下面两段代码都能让 `task_a()` 和 `task_b()` 并发运行，它们的调度行为和类型约束有什么本质差异？

```rust
// 写法 A
let (ra, rb) = tokio::join!(task_a(), task_b());

// 写法 B
let ha = tokio::spawn(task_a());
let hb = tokio::spawn(task_b());
let (ra, rb) = (ha.await.unwrap(), hb.await.unwrap());
```

> 参考解析：
> - **写法 A（`tokio::join!`）**：两个 Future 在**同一个当前任务（同一线程）**上交替轮询并发执行，**不能并行利用多核 CPU**；但它开销极低，且**不要求 `Send` 和 `'static`**（可以直接借用当前函数的局部引用）。
> - **写法 B（`tokio::spawn`）**：把两个 Future 作为独立任务提交给 Tokio 工作窃取调度器，**可以在不同工作线程上真正并行执行**；但代价是每个任务都必须满足 `Send + 'static` 且涉及任务堆分配。

---

## 题 3：取消安全（Cancellation Safety）判断

在一个事件循环中，你使用 `tokio::select!` 同时监听：
- 分支 1：`rx.recv()`（`tokio::sync::mpsc::Receiver`）
- 分支 2：`tokio::time::sleep(Duration::from_secs(1))`（心跳定时器）

当 1 秒定时器率先触发并取消了本次 `rx.recv()` 时，通道里正在排队的消息会丢失吗？如果把分支 1 换成 `BufReader::read_line(&mut line)` 呢？

> 参考解析：
> - **`mpsc::Receiver::recv()` 是取消安全的**：它要么完整取出一条消息并返回 `Some(msg)`，要么在未取出任何消息的状态下被 Drop，**绝不会丢失消息**。
> - **`AsyncBufReadExt::read_line(&mut line)` 不是取消安全的**：如果网络只发来了半行 `"hello"`（还没收到 `\n`），此时定时器触发取消了 `read_line`，这部分已经读入 `line` 的半截数据在下一次循环若重新传入空字符串就会丢失或造成帧错乱。面对流式 I/O，应将读取缓冲留在循环外或使用 `read_buf`。

---

## 题 4：在异步任务中调用同步阻塞代码的危害

如果在 4 核机器的 Tokio 多线程运行时中，有 4 个并发请求各自调用了 `std::thread::sleep(Duration::from_secs(5))`（或执行 5 秒同步 SQLite 查询），对第 5 个原本只需 1ms 的 `/health` 接口会产生什么影响？如何避免？

> 参考解析：
> 4 核机器默认创建 4 个 Tokio 工作线程，这 4 个阻塞调用会**同时占满全部 4 个工作线程长达 5 秒**，导致第 5 个轻量的 `/health` 请求完全得不到轮询机会，延迟飙升至 5 秒（**工作线程饿死 / Starvation**）。
> 正确做法：异步休眠使用 `tokio::time::sleep`；无法异步化的同步 I/O 或耗时 CPU 计算必须放到 `tokio::task::spawn_blocking(move || ...)` 中执行。
