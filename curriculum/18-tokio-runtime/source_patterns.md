# 第 18 课真实项目源码精读指南

## 检索目标（用于关联的本地 Rust 仓库）

在关联的异步 Rust 项目中查找 Tokio 运行时编排模式：
1. `tokio::spawn` 与 `tokio::task::spawn_blocking` 的分工边界。
2. `tokio::select!` 中的分支设计与 `biased;` / `pin!` 的用法。
3. `tokio::time::timeout` 如何包裹网络请求或上游调用。
4. `std::sync::Mutex` 如何通过 `{ ... }` 缩小临界区确保不跨 `.await`。

## 推荐 `rg` 检索模式

```bash
rg -n "tokio::spawn|spawn_blocking" --type rust
rg -n "tokio::select!|tokio::join!|tokio::try_join!" --type rust
rg -n "tokio::time::timeout" --type rust
```

## 黑盒降噪提示

- 如果在大型项目中看到 `tokio::task::JoinSet` 或 `futures::stream::FuturesUnordered`，告知学习者：它们是“动态数量的 `join!`/`select!`”，专门用于管理运行时才确定数量的并发任务集合（第 20 课里程碑也会用到 `JoinSet`）。
- 如果看到 `#[tracing::instrument]` 宏挂在 `async fn` 上，它只是用于异步上下文链路日志追踪的宏，不影响异步语义。

## 兜底赏析片段（未关联仓库或无匹配时使用）

**来源：工业级 Hedged Request（对冲请求 / 慢节点兜底）模式**

```rust
use std::time::Duration;
use tokio::time::sleep;

/// 先请求主节点；若在 hedge_after 内未返回，再并发发起备节点请求，谁先成功用谁！
pub async fn hedged_fetch<F1, F2, T>(
    primary: F1,
    backup: F2,
    hedge_after: Duration,
) -> T
where
    F1: std::future::Future<Output = T>,
    F2: std::future::Future<Output = T>,
{
    tokio::pin!(primary);

    tokio::select! {
        res = &mut primary => res,
        () = sleep(hedge_after) => {
            // 主节点超时未归，但不立刻取消主节点，而是让主节点与备节点竞速
            tokio::select! {
                res = &mut primary => res,
                res = backup => res,
            }
        }
    }
}
```

**解读要点**：
- 通过 `tokio::pin!(primary)` 将主请求固定在栈上，第一轮 `select!` 用 `&mut primary` 借用它。
- 如果 `hedge_after` 定时器先到期，主请求**不会被丢弃浪费**，而是在内层 `select!` 中继续和 `backup` 赛跑；最终胜出的一方返回结果，另一方被自动 Drop 取消。
- 这正是 Google《The Tail at Scale》经典长尾延迟优化在 Rust 中的十几行零开销实现。
