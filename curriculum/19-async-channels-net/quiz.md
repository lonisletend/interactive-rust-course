# 第 19 课概念微测验（供 Skill 交互提问使用，严禁提前展示参考解析）

## 题 1：四种 `tokio::sync` 通道的精准选型

请为以下 4 个场景分别选出最合适的通道（`mpsc` / `oneshot` / `broadcast` / `watch`）：
1. 配置中心每 10 秒拉取一次最新路由表，多个 worker 只需要看到**最新一份**配置，不关心历史中间版本。
2. HTTP 处理任务需要向后台数据库连接 Actor 发送一次查询，并拿回本次查询的唯一结果。
3. 实时聊天室把某用户发的消息推送给当前房间内所有在线连接，每条消息都不能漏。
4. 100 个前端连接并发把审计日志投递给唯一的落盘写入任务，且需要在磁盘变慢时施加背压。

> 参考解析：
> 1. **`watch`**：只保留最新状态，多消费者按需读取或等待变更，天然适合配置热更新与停机信号。
> 2. **`mpsc` + `oneshot`**（针对单次回复本身是 **`oneshot`**）：请求走 `mpsc`，回复句柄走 `oneshot`。
> 3. **`broadcast`**：多对多消息扇出，保留环形缓冲中的历史消息流（若某客户端太慢落后，会收到 `RecvError::Lagged(n)` 提示）。
> 4. **有界 `mpsc`**：多生产者单消费者队列，缓冲区满时自动 `.send().await` 形成背压。

---

## 题 2：`BufReader::read_line` 的两个经典线上 Bug

下面这段服务端连接处理代码藏着两个非常隐蔽的经典 Bug，请全部指出：

```rust
let mut reader = BufReader::new(read_half);
let mut line = String::new();
loop {
    let _n = reader.read_line(&mut line).await?;
    write_half.write_all(line.as_bytes()).await?;
}
```

> 参考解析：
> 1. **忽略 EOF（`n == 0`）导致 CPU 100% 死循环**：当客户端断开连接时，`read_line` 会持续立即返回 `Ok(0)` 而不是 `Err`，程序会无限空转。必须判断 `if n == 0 { break; }`。
> 2. **未清空 `line` 缓冲区**：`read_line` 会把新行**追加**到 `line` 末尾而不是覆盖！客户端发 `"A\n"` 再发 `"B\n"`，第二次会回复 `"A\nB\n"`，内存也会随连接时长无限增长。每次循环前或处理完后必须 `line.clear()`。

---

## 题 3：为什么使用 `watch::Receiver<bool>` 做优雅退出时要先检查 `*rx.borrow()`？

假设停机控制器在服务端进入主循环前就已经调用了 `shutdown_tx.send(true)`，而服务端代码直接写成：

```rust
tokio::select! {
    res = listener.accept() => { /* ... */ }
    _ = shutdown_rx.changed() => break,
}
```

会发生什么问题？该如何写出零竞态的判断？

> 参考解析：
> 如果 `shutdown_rx` 在克隆或检查时其最新值**已经被标记为“已读”（seen）且值为 `true`**，再调用 `shutdown_rx.changed().await` 会一直等待“下一次变化”，导致服务端错过停机信号！
> 正确写法是在每次 `loop` 开头先检查 `if *shutdown_rx.borrow() { break; }`（或使用 `borrow_and_update()` 后检查 bool 值，再进入 `select!`），彻底消除“先发信号、后监听”的竞态窗口。

---

## 题 4：Actor 模式何时自动释放后台任务？

在 `mpsc` Actor 模式中，如果后台任务写成 `while let Some(cmd) = rx.recv().await { ... }`，我们是否还需要专门再写一个 `Cmd::Shutdown` 消息才能让后台任务退出？

> 参考解析：
> **通常不需要！** 当外部所有持有 `mpsc::Sender`（即所有克隆的 `Handle`）都被 Drop 后，通道自动关闭；`rx.recv().await` 在消费完队列里残留的消息后会返回 `None`，`while let` 循环自然结束，后台任务优雅退出并释放所持有的全部资源。这也是 Rust 所有权模型（RAII）在异步并发中的绝妙体现。
