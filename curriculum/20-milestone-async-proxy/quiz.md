# 第 20 课概念微测验（供 Skill 交互提问使用，严禁提前展示参考解析）

## 题 1：为什么 `Semaphore` 许可必须在 `tokio::spawn` 之前获取？

对比以下两种写法，在遭遇每秒 5 万次瞬时连接洪峰（`max_connections = 100`）时，内存与稳定性有何本质差异？

```rust
// 写法 A：在 spawn 之前获取许可
let Ok(permit) = semaphore.clone().try_acquire_owned() else {
    drop(stream);
    continue;
};
tokio::spawn(async move {
    let _permit = permit;
    handle(stream).await;
});

// 写法 B：先 spawn 再在任务内 acquire
let sem = semaphore.clone();
tokio::spawn(async move {
    let _permit = sem.acquire_owned().await.unwrap();
    handle(stream).await;
});
```

> 参考解析：
> - **写法 A** 在创建任务之前就截断了超额流量：最多只存在 100 个连接任务，超出部分零任务分配、立即释放 socket，内存严格有界。
> - **写法 B** 会瞬间为 5 万个连接全部创建 Tokio 任务对象、分配堆内存并占用 5 万个操作系统文件描述符（FD），即使它们都卡在 `acquire_owned().await` 上不转发数据，也足以引发 **OOM 或 `EMFILE`（Too many open files）** 故障。

---

## 题 2：在 `copy_bidirectional` 场景下，RAII `Drop` 守卫相比函数末尾手动减一的优势是什么？

如果我们在连接任务里写：
```rust
metrics.active_connections.fetch_add(1, Ordering::Relaxed);
let _ = proxy_connection(...).await;
metrics.active_connections.fetch_sub(1, Ordering::Relaxed);
```
在什么情况下 `fetch_sub(1)` **永远不会被执行**？用自定义 `struct ActiveGuard` 实现 `Drop` 为何能彻底解决？

> 参考解析：
> 如果连接任务被外层 `tokio::select!` 取消、`JoinHandle::abort()` 强行终止，或中间发生提前 `return` / `?` 传播 / `panic`，`proxy_connection(...).await` 之后的代码**根本不会执行**，导致 `active_connections` 计数永久泄露（越来越大）。
> 而封装在 `ActiveGuard` 的 `Drop::drop` 中时，Rust 运行时保证无论是正常返回、早返回、`Future` 被取消 Drop 还是栈展开，`drop` 都会被确定性调用，确保指标与 `OwnedSemaphorePermit` 零泄露。

---

## 题 3：为什么本课指标统计使用 `AtomicU64` 的 `Ordering::Relaxed` 就足够，而不需要 `SeqCst` 或 `Mutex`？

在 `ProxyMetrics` 中统计 `total_accepted`、`bytes_to_upstream` 等监控计数器时，使用 `Ordering::Relaxed` 为什么安全且高效？

> 参考解析：
> 这些监控指标彼此之间不承担跨线程内存同步（Happens-Before）的护栏职责——我们只需要保证单次自增/累加是**原子不可分割**的（不会出现多线程读-改-写丢增量），并不依赖它们去发布其他非原子共享数据结构。`Ordering::Relaxed` 在多核 CPU 上可以编译为最轻量的原子指令（无多余全内存屏障），性能远高于 `Mutex` 且绝不会造成阻塞。
