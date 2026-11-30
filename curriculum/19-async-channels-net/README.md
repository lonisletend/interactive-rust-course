# 第 19 课：异步通信与网络编程（Async Channels & Networking）

> 预计学习时长：55 分钟 ｜ Rust 2024 Edition ｜ 依赖：`tokio`

## 学习目标

1. 精通 `tokio::sync` 四大异步通道（`mpsc` / `oneshot` / `broadcast` / `watch`）的适用场景与背压（Backpressure）特性，学会按需选型。
2. 掌握 Rust 异步工程中最经典的 **Actor 模式（`mpsc` + `oneshot` 请求-响应）**，用“消息传递”彻底替代共享锁。
3. 熟练使用 `tokio::net::{TcpListener, TcpStream}` 与 `AsyncBufReadExt` / `AsyncWriteExt` 实现基于行协议（Line-Delimited Framing）的并发 TCP 服务。
4. 掌握生产级 **优雅退出（Graceful Shutdown）** 范式：使用 `tokio::sync::watch` 广播停机信号，在 accept 循环与活跃连接处理中协同收尾。

---

## 跨语言心智模型对照

| 概念 | Go | JavaScript / Python | Rust (`tokio`) |
| :--- | :--- | :--- | :--- |
| 有界队列 / 背压 | `make(chan T, cap)` | 需第三方队列或 `asyncio.Queue(maxsize)` | **`tokio::sync::mpsc::channel(cap)`**（队列满时 `.send().await` 自动背压） |
| 单次请求回复 | 临时 1 缓冲 `chan Resp` | `Promise` / `asyncio.Future` | **`tokio::sync::oneshot`**（零额外堆循环，一次消费即释放） |
| 一对多广播 | 手写 pub/sub 或扇出 goroutine | `EventEmitter` / Redis pubsub | **`tokio::sync::broadcast`**（环形缓冲，慢消费者收 `Lagged` 告警） |
| 停机信号 / 最新状态 | `context.WithCancel` / `close(done)` | `AbortSignal` / `asyncio.Event` | **`tokio::sync::watch`**（多订阅者、保留最新值、`changed().await` 取消安全） |
| TCP 服务模型 | `net.Listen` + 每连接一 `go handle(conn)` | `net.createServer` / `asyncio.start_server` | **`TcpListener::bind` + 每连接一 `tokio::spawn`** + `BufReader`/`AsyncWriteExt` |

---

## 核心概念精讲

### 1. `tokio::sync` 四大通道选型矩阵

| 通道 | 生产/消费 | 容量模型 | 核心用途 |
| :--- | :--- | :--- | :--- |
| **`mpsc`** | 多对一（MP-SC） | 有界（推荐）/ 无界 | 工作队列、Actor 命令入口、日志聚合 |
| **`oneshot`** | 一对一（SP-SC） | 恰好 1 条 | 与 `mpsc` 搭配构成**请求-响应**；回传后台任务单次结果 |
| **`broadcast`** | 多对多（MP-MC） | 固定环形缓冲 | 聊天室广播、事件总线、实时行情推送（注意处理 `RecvError::Lagged`） |
| **`watch`** | 单/多对多（MC） | 仅保留**最新 1 份值** | **优雅关闭（Graceful Shutdown）**、配置热更新、健康状态发布 |

### 2. Actor 模式：`mpsc` + `oneshot` 消灭共享锁

在异步服务中，与其把 `HashMap` 塞进 `Arc<tokio::sync::Mutex<...>>` 到处抢锁，不如把数据**独占**在一个后台 Tokio 任务里，对外只暴露轻量可 `Clone` 的 `Handle`：

```rust
enum Cmd {
    Get { key: String, reply: oneshot::Sender<Option<String>> },
    Set { key: String, val: String, reply: oneshot::Sender<()> },
}
```

调用方通过 `mpsc::Sender<Cmd>` 发送命令并附带一个 `oneshot::Sender`，然后 `.await` 对应的 `oneshot::Receiver` 拿到结果：
- 状态无锁、无死锁、无竞态；
- 有界 `mpsc` 天然提供背压；
- 所有 `Handle` 被 Drop 后，`rx.recv().await` 返回 `None`，后台 Actor 自动优雅退出！

### 3. TCP 流与行协议成帧（Framing）

TCP 是**面向字节流（Byte Stream）**的协议，没有消息边界——客户端一次 `write_all(b"PING\nECHO hi\n")` 可能被服务端一次读出，也可能被拆成多次到达。

对于文本协议，最简洁的成帧方式是**换行符分隔（Line-Delimited）**：
- 使用 `stream.into_split()` 将 `TcpStream` 拆分为 `OwnedReadHalf` 与 `OwnedWriteHalf`（或使用 `stream.split()` 借用拆分）。
- 用 `tokio::io::BufReader::new(reader)` 包裹读半部，调用 `read_line(&mut line).await`：
  - 返回 `Ok(0)` 表示对端已关闭写半部（**EOF**），必须立即跳出循环结束连接！
  - 返回 `Ok(n)` 时记得处理完本行后 `line.clear()`，避免下一行追加到旧内容后面！
- 写回响应后务必调用 `writer.write_all(...).await`（如有 `BufWriter` 还需 `flush().await`）。

### 4. 用 `watch` 实现优雅退出（Graceful Shutdown）

生产级网络服务绝不能直接 `kill -9`，而应遵循标准优雅退出流程：
1. 创建停机通道：`let (shutdown_tx, shutdown_rx) = watch::channel(false);`。
2. **Accept 循环**：先检查 `*shutdown.borrow()`，再在 `tokio::select!` 中同时等待 `listener.accept()` 和 `shutdown.changed()`。
3. **每个连接任务**也持有 `shutdown.clone()`：当停机信号到来时，空闲连接能及时感知并退出循环，而非永久阻塞等待客户端输入。
4. 停机触发后，停止接受新连接，并用 `tokio::task::JoinSet`（或收集句柄）等待所有已建立连接任务清理收尾完毕再退出进程。

---

## 常见坑点速查

1. **忘记处理 `read_line` 返回 `Ok(0)`（EOF 死循环）**：对端断开连接后，`read_line` 不会报错，而是不断立刻返回 `Ok(0)`；不检查 `n == 0` 会让 CPU 飙到 100%！
2. **忘记 `line.clear()`**：`BufReader::read_line(&mut line)` 是**追加**写入而非覆盖！每次循环处理完必须 `line.clear()`。
3. **滥用 `mpsc::unbounded_channel()`**：生产速率高于消费速率时会无限吃光内存导致 OOM；生产代码默认使用有界 `mpsc::channel(capacity)`。
4. **未处理 `watch` 初始值已为 `true` 的边界情况**：`shutdown.changed().await` 只在值**发生变化**时触发；如果在进入 `select!` 之前发送端就已经发了 `true`，直接调用 `changed().await` 可能会错过信号！务必在循环开头先检查 `if *shutdown.borrow() { break; }`。

---

## 动手体验示例

```bash
cargo run --manifest-path curriculum/19-async-channels-net/examples/Cargo.toml
```

体验 `mpsc + oneshot` 计数器 Actor、`broadcast` 多订阅者广播，以及绑定 `127.0.0.1:0` 的行协议 TCP 回显服务与 `watch` 优雅退出。

## 延伸参考

- [Tokio 官方教程 - Channels & Framing](https://tokio.rs/tokio/tutorial/channels)
- [Tokio 官方主题 - Graceful Shutdown](https://tokio.rs/tokio/topics/shutdown)
- [Alice Ryhl - Actors with Tokio](https://ryhl.io/blog/actors-with-tokio/)
