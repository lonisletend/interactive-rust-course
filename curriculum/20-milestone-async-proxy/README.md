# 第 20 课：【里程碑实战 3】异步并发代理服务（Async TCP Proxy）

> 预计学习时长：60 分钟 ｜ Rust 2024 Edition ｜ 依赖：`tokio`

## 学习目标

本课是**阶段四综合实战**，把前 3 课的 `Future` / Tokio 调度 / `select!` / 异步通道 / `TcpListener` 与优雅退出串联成一个工业级的异步并发 TCP 代理服务：

1. 使用 `tokio::io::copy_bidirectional` 实现零手写缓冲循环的全双工 TCP 双向流量转发。
2. 掌握基于 `Arc<tokio::sync::Semaphore>`（`try_acquire_owned` / `acquire_owned`）的**并发连接限流与负载保护（Load Shedding）**。
3. 使用原子计数器（`AtomicUsize` / `AtomicU64`）与 **RAII `Drop` 守卫（Guard）** 实现异常安全、取消安全的实时指标统计。
4. 综合运用 `tokio::sync::watch`、`tokio::task::JoinSet`（含运行期回收已完成任务）与 `tokio::time::timeout` 构建零泄露、可优雅关闭的网络服务架构。

---

## 跨语言心智模型对照

| 架构组件 | Go (`net` + `context`) | Node.js (`net.Socket.pipe`) | Rust (`tokio`) |
| :--- | :--- | :--- | :--- |
| 全双工转发 | 2 个 goroutine 各自 `io.Copy` + `CloseWrite` | `inbound.pipe(outbound)` + 错误事件联动 | **`tokio::io::copy_bidirectional(&mut a, &mut b)`**（单 Future 自动处理双向半关闭与字节计数） |
| 并发连接限流 | 带缓冲 `chan struct{}` 令牌桶 | 手写计数器（易在异常路径漏减） | **`Arc<Semaphore>` + `OwnedSemaphorePermit`**（RAII 自动归还，永不泄露） |
| 活跃数统计 | `defer atomic.AddInt64(&active, -1)` | `finally` / `close` 回调 | **自定义 `ActiveGuard` 实现 `Drop`**（即使任务被 `select!` 取消也保证扣减） |
| 任务生命周期回收 | `sync.WaitGroup` | 无显式任务句柄 | **`tokio::task::JoinSet`**（运行中动态回收已完成任务 + 停机时统一 drain） |

---

## 核心架构设计

```text
                    +-------------------------------------------------+
  Client 1..N  ---> |  TcpListener::accept()  <-- select! --> watch   |
                    |        |                                        |
                    |  Semaphore::try_acquire_owned()                 |
                    |   ├── Err -> rejected_connections += 1 (Drop)   |
                    |   └── Ok(permit) -> ActiveGuard + JoinSet::spawn|
                    |           |                                     |
                    |   timeout(connect_timeout, TcpStream::connect)  |
                    |           |                                     |
                    |   copy_bidirectional(&mut in, &mut out)         |
                    |     <-- select! --> conn_shutdown.changed()     |
                    |           |                                     |
                    |   累加 bytes_to_upstream / bytes_to_client      |
                    +-----------------------|-------------------------+
                                            v
                                     Upstream Server
```

### 关键工程技巧精讲

#### 1. `try_acquire_owned()` vs `acquire_owned().await`
- **`try_acquire_owned()`（快速失败 / 过载保护）**：当并发连接数已达 `max_connections` 上限时，立即拒绝新连接并记录 `rejected_connections`，保护上游和本机文件描述符不被打爆。
- **`acquire_owned().await`（排队背压）**：在连接池或内部任务队列中让新请求异步排队等待空位。注意务必在拿到 `permit` 之后再 `tokio::spawn`，把 `OwnedSemaphorePermit` 移入任务内部持有直到连接结束。

#### 2. 为什么用 RAII `ActiveGuard` 而不是在函数末尾手写 `fetch_sub(1)`？
在异步代码中，一个连接任务随时可能：
- 在连接上游超时或失败时提前 `return`；
- 在读写报错时提前退出；
- 被外层 `select!` 或 `abort()` 取消（Drop）。

把 `active_connections.fetch_sub(1, Ordering::Relaxed)` 和 `_permit: OwnedSemaphorePermit` 一起封装进一个轻量结构体并实现 `Drop`，就能保证**无论以任何路径退出，活跃连接数与信号量许可 100% 精确归还**！

#### 3. 避免 `JoinSet` 内存泄漏
如果服务长期运行处理数百万个短连接，只往 `JoinSet` 里 `spawn` 而不清理，已完成的任务元数据会持续累积。在主 `select!` 循环中加一条分支：
```rust
Some(_) = tasks.join_next(), if !tasks.is_empty() => {}
```
即可在服务运行期间随用随回收，停机时再 `while tasks.join_next().await.is_some() {}` 等待剩余连接收尾。

---

## 常见坑点速查

1. **在 `tokio::spawn` 内部才申请 `Semaphore` 许可**：这会导致高并发洪峰时已经瞬间创建了数十万个挂起的任务对象占用巨量内存！**必须在 `spawn` 之前**就获取许可（`try_acquire_owned` 或 `acquire_owned`），再把 `permit` 移入新任务。
2. **跨 `.await` 持有同步锁统计指标**：连接计数与流量字节统计属于高频热点路径，直接使用 `AtomicUsize` / `AtomicU64`（无锁、零阻塞），绝不要套 `Mutex`。
3. **测试硬编码端口（如 `127.0.0.1:8080`）**：并行运行测试时会立刻触发 `AddrInUse` 冲突。集成测试一律绑定 `127.0.0.1:0`，通过 `listener.local_addr()` 获取系统分配的空闲端口。

---

## 动手体验示例

```bash
cargo run --manifest-path curriculum/20-milestone-async-proxy/examples/Cargo.toml
```

运行内置的“上游回显服务 + 限流 TCP 代理 + 并发客户端 + 优雅退出”完整闭环演示，观察实时转发字节数、限流触发与零残留退出。

## 延伸参考

- [Tokio 官方文档 - `tokio::io::copy_bidirectional`](https://docs.rs/tokio/latest/tokio/io/fn.copy_bidirectional.html)
- [Tokio 官方文档 - `tokio::sync::Semaphore`](https://docs.rs/tokio/latest/tokio/sync/struct.Semaphore.html)
- [Tokio 官方文档 - `tokio::task::JoinSet`](https://docs.rs/tokio/latest/tokio/task/struct.JoinSet.html)
