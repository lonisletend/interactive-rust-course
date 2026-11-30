# 第 19 课真实项目源码精读指南

## 检索目标（用于关联的本地 Rust 仓库）

在关联的异步网络或服务型 Rust 项目中查找：
1. `tokio::sync::{mpsc, oneshot, broadcast, watch}` 的真实声明与消息 `enum` 设计。
2. `TcpListener::bind` + `accept()` 循环与连接任务派发结构。
3. 优雅关闭信号（`watch`、`CancellationToken`、`tokio::signal::ctrl_c`）如何向下游任务传播。

## 推荐 `rg` 检索模式

```bash
rg -n "tokio::sync::(mpsc|oneshot|broadcast|watch)" --type rust
rg -n "TcpListener::bind|into_split|BufReader::new" --type rust
rg -n "shutdown|ctrl_c|changed\(\)\.await" --type rust
```

## 黑盒降噪提示

- 如果在真实项目（如 `mini-redis`、`tonic`、`hyper`）中看到 `tokio_util::sync::CancellationToken` 或 `tokio_util::codec::Framed`，告诉学习者：
  - `CancellationToken` 是 `tokio-util` 对停机信号广播的高层封装（底层思路与 `watch` 完全一致）；
  - `Framed` 是把二进制/文本协议拆包（`Decoder`）与封包（`Encoder`）抽象成 `Stream` / `Sink` 的工具，原理就是对 `BufReader` + 字节缓冲的进一步抽象。

## 兜底赏析片段（未关联仓库或无匹配时使用）

**来源：`mini-redis` 风格的 `Shutdown` 信号监听封装**

```rust
use tokio::sync::broadcast;

/// 封装优雅关闭监听器，确保每个连接任务都能幂等感知停机事件
pub struct Shutdown {
    is_shutdown: bool,
    notify: broadcast::Receiver<()>,
}

impl Shutdown {
    pub fn new(notify: broadcast::Receiver<()>) -> Self {
        Self {
            is_shutdown: false,
            notify,
        }
    }

    pub fn is_shutdown(&self) -> bool {
        self.is_shutdown
    }

    pub async fn recv(&mut self) {
        // 如果已经收到过停机信号，立即返回，避免重复等待
        if self.is_shutdown {
            return;
        }
        // 无论是收到显式广播，还是发送端被 Drop（Closed），都视为停机
        let _ = self.notify.recv().await;
        self.is_shutdown = true;
    }
}
```

**解读要点**：
- 即使发送端不显式调用 `send(())`，只要持有 `Sender` 的主控组件将其 `drop`，所有 `Receiver::recv().await` 都会立刻收到 `Err(Closed)` 唤醒——这是 Tokio 中广泛使用的“Drop 即广播停机”惯用法。
- 用 `is_shutdown: bool` 做幂等缓存，避免在同一连接任务中多次调用 `recv()` 时挂死。
