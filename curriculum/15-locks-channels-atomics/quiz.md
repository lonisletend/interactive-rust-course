# 第 15 课概念微测验（供 Skill 交互提问使用，严禁提前展示参考解析）

## 题 1：为什么 `for msg in rx` 会永久卡死？

下面这段代码编译无任何警告，但运行时永远不会退出。问题出在哪里？如何一行修复？

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();
    for i in 0..3 {
        let tx_i = tx.clone();
        thread::spawn(move || {
            tx_i.send(i).unwrap();
        });
    }
    for msg in rx {
        println!("got {msg}");
    }
}
```

> 参考解析：
> 原因在于主线程手中还持有最初的 `tx` 没有被释放！`mpsc::Receiver` 只有在**全部 `Sender` 实例都 Drop 后**才会关闭通道结束迭代。虽然 3 个子线程结束后 `tx_i` 都被释放了，但主线程的 `tx` 一直存活到 `main` 末尾，导致 `for msg in rx` 永远等待下一条消息。
> 一行修复：在 `for msg in rx` 之前加上 `drop(tx);`。

---

## 题 2：隐蔽的持锁并发退化 Bug

某开发者写了如下线程池消费循环，运行结果正确，但多核压测发现吞吐量和单线程一模一样！为什么？

```rust
while let Ok(job) = job_rx.lock().unwrap().recv() {
    expensive_work(job);
}
```

> 参考解析：
> 在 Rust 中，`while let` 条件表达式中创建的临时值（这里是 `MutexGuard`）的生命周期会**延续到整个循环体块结束**！
> 因此，当一个工作线程收到 `job` 后，它会在执行 `expensive_work(job)` 的整个过程中一直握着 `job_rx` 的互斥锁，其余所有工作线程都卡在 `job_rx.lock()` 上动弹不得，彻底退化为单线程串行执行。
> 修复方式：用独立代码块先取走任务并立即释放 `MutexGuard`：
> ```rust
> loop {
>     let job = { job_rx.lock().unwrap().recv() };
>     match job {
>         Ok(job) => expensive_work(job),
>         Err(_) => break,
>     }
> }
> ```

---

## 题 3：为什么 `load` + `store` 不能替代 `compare_exchange`？

如果想实现“多线程中只允许第一个到达的线程触发初始化”，下面写法有什么并发缺陷？

```rust
if !initialized.load(Ordering::Acquire) {
    initialized.store(true, Ordering::Release);
    run_once_init();
}
```

> 参考解析：
> 这是一个典型的 **TOCTOU（Check-Then-Act）竞态条件**：线程 A 和线程 B 可能同时执行 `load` 都读到 `false`，随后双双执行 `store(true)` 并各自调用一次 `run_once_init()`，破坏“仅执行一次”的契约。
> 正确做法是使用单条原子读-改-写指令：`if initialized.compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire).is_ok()`（或 `!initialized.swap(true, Ordering::AcqRel)`；如果是真正的一次性延迟初始化，标准库还提供了现成的 `std::sync::Once` / `OnceLock`）。

---

## 题 4：`Relaxed` 内存序什么时候安全，什么时候危险？

在多线程程序中，用 `AtomicU64::fetch_add(1, Ordering::Relaxed)` 统计总请求数通常是安全的；但用 `AtomicBool::store(true, Ordering::Relaxed)` 通知另一线程“数据已准备好可以读取”却是危险的。为什么？

> 参考解析：
> - 独立请求计数器只关心“加 1 操作本身不丢更新”（原子性），不依赖它去同步其他内存地址上的写入顺序，因此 `Relaxed` 足够且开销最低。
> - 而“标志位发布数据”依赖跨线程的内存可见顺序：在 `Relaxed` 下，CPU 或编译器可能把标志位写入重排到实际数据写入之前，导致消费线程看到 `ready == true` 却读到了未初始化或旧的数据！发布-订阅场景必须使用 **`Release`（写）+ `Acquire`（读）** 配对建立 Happens-Before 关系。
