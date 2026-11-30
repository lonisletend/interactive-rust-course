# 第 17 课真实项目源码精读指南

## 检索目标（用于关联的本地 Rust 仓库）

在关联仓库中查找底层 `Future` 手写实现、`Pin` 使用以及现代异步 Trait 定义：
1. `impl Future for ...` 手动实现 `fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<...>` 的状态机。
2. `std::pin::pin!` / `Box::pin` / `Pin::new` 的固定模式。
3. Trait 中的原生 `async fn` 或 `impl Future<Output = ...> + Send` 写法。

## 推荐 `rg` 检索模式

```bash
rg -n "impl.*Future for" --type rust
rg -n "fn poll\(" --type rust
rg -n "Pin<&mut|Box::pin|pin!\(" --type rust
rg -n "cx\.waker\(\)" --type rust
```

## 黑盒降噪提示

- 如果在成熟项目（如 `tokio`、`hyper`、`tower`）中看到 `pin_project!` 或 `#[pin_project]` 宏，告知学习者：那是用来安全生成**结构化 Pin 投影**（对结构体内部 `!Unpin` 字段取 `Pin<&mut Field>`）的过程宏，本质上是对 `Pin::map_unchecked_mut` 的安全封装，先关注 `poll()` 的状态流转与 `Poll::Pending` / `Poll::Ready` 逻辑即可。
- 如果看到 `ready!(...)` 宏，它等价于 `match expr { Poll::Ready(t) => t, Poll::Pending => return Poll::Pending }`（类似异步版的 `?` 运算符）。

## 兜底赏析片段（未关联仓库或无匹配时使用）

**来源：标准库 / `futures-util` 风格的 `YieldNow` 与单线程唤醒模式**

```rust
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

/// 主动让出当前任务一次执行机会，让执行器调度队列中的其他就绪任务
pub struct YieldNow {
    yielded: bool,
}

impl Future for YieldNow {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.yielded {
            return Poll::Ready(());
        }
        self.yielded = true;
        // 关键：在返回 Pending 之前立即唤醒 waker，
        // 告诉执行器“我让出这一次，但请把我重新放回就绪队列”
        cx.waker().wake_by_ref();
        Poll::Pending
    }
}
```

**解读要点**：
- `YieldNow` 只含一个 `bool` 字段，因此自动实现 `Unpin`；`mut self: Pin<&mut Self>` 通过 `DerefMut` 可以直接读写 `self.yielded`，完全不需要 `unsafe`。
- 第一次 `poll` 将 `yielded` 置为 `true`、调用 `cx.waker().wake_by_ref()` 并返回 `Poll::Pending`，防止任务饿死（忘记唤醒就会永久挂起）；第二次 `poll` 直接返回 `Poll::Ready(())`。
- 这段仅 15 行的代码是 `tokio::task::yield_now()` 的核心原理缩影。
