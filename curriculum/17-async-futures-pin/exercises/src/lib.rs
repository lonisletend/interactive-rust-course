//! 第 17 课练习：异步原理、`Future`、`Waker`、`Pin` 与 Rust 2024 异步抽象
//!
//! 本课全程仅使用 Rust 标准库（无外部依赖），完成后运行 `verify_exercise.sh 17` 验证。

use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

/// 任务 1：仅用标准库手写单线程 `block_on` 执行器
///
/// 要求：
/// 1. 定义一个实现 `std::task::Wake` 的结构体，持有当前线程句柄 `std::thread::Thread`，
///    在 `wake` / `wake_by_ref` 中调用 `unpark()`。
/// 2. 使用 `std::pin::pin!(future)` 将 `future` 固定在栈上。
/// 3. 循环 `poll`：
///    - 返回 `Poll::Ready(val)` 时直接返回 `val`；
///    - 返回 `Poll::Pending` 时调用 `std::thread::park()` 挂起等待唤醒（不要忙等）。
pub fn block_on<F: Future>(future: F) -> F::Output {
    let _ = future;
    todo!("实现基于 Thread::park/unpark 与 std::task::Wake 的单线程 block_on")
}

/// 任务 2：手写一个按步数让出执行权的 `Countdown` Future
///
/// 语义：
/// - `Countdown::new(steps)` 构造一个需要让出 `steps` 次的 Future。
/// - 每次被 `poll` 时统计总轮询次数 `polls`（从 1 开始计数）：
///   - 若 `remaining > 0`：将 `remaining` 减 1，调用 `cx.waker().wake_by_ref()` 通知执行器，
///     并返回 `Poll::Pending`。
///   - 若 `remaining == 0`：返回 `Poll::Ready(polls)`（因此总轮询次数等于 `steps + 1`）。
pub struct Countdown {
    remaining: usize,
    polls: usize,
}

impl Countdown {
    pub fn new(steps: usize) -> Self {
        let _ = steps;
        todo!("初始化 Countdown")
    }
}

impl Future for Countdown {
    type Output = usize;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let _ = (self, cx);
        todo!("实现 Countdown::poll，注意返回 Pending 前必须唤醒 waker")
    }
}

/// 任务 3A：只轮询一次的辅助函数 `poll_once`
///
/// 要求：
/// 使用标准库 `std::task::Waker::noop()` 构造 `Context`，对固定后的 `fut` 调用一次 `poll`：
/// - 若就绪则返回 `Some(output)`
/// - 若仍为 `Poll::Pending` 则返回 `None`
pub fn poll_once<F: Future>(fut: Pin<&mut F>) -> Option<F::Output> {
    let _ = fut;
    todo!("使用 Waker::noop() 对 fut 执行单次轮询")
}

/// 任务 3B：按顺序执行一组堆固定异构 Future（`Pin<Box<dyn Future<Output = i32>>>`）
///
/// 提示：每个元素本身已经通过 `Box::pin(...)` 固定在堆上，可直接 `.await`。
pub async fn run_all_boxed(futures: Vec<Pin<Box<dyn Future<Output = i32>>>>) -> Vec<i32> {
    let _ = futures;
    todo!("依次 .await 每个堆固定 Future 并收集结果")
}

/// 任务 4A：Rust 2024 `async` 闭包高阶函数
///
/// 对切片 `items` 中的每个元素依次调用异步闭包 `f(item).await`，按原顺序收集结果。
pub async fn map_async<F>(items: &[i32], f: F) -> Vec<i32>
where
    F: AsyncFn(i32) -> i32,
{
    let _ = (items, f);
    todo!("使用 Rust 2024 AsyncFn 依次映射所有元素")
}

/// 任务 4B：Rust 2024 原生 Trait `async fn`（AFIT）
#[allow(async_fn_in_trait)]
pub trait AsyncResolver {
    async fn resolve(&self, host: &str) -> Option<String>;
}

/// 内存域名解析器
pub struct MemoryResolver {
    records: HashMap<String, String>,
}

impl MemoryResolver {
    pub fn new(records: HashMap<String, String>) -> Self {
        Self { records }
    }
}

impl AsyncResolver for MemoryResolver {
    async fn resolve(&self, host: &str) -> Option<String> {
        let _ = (&self.records, host);
        todo!("异步查询内存记录（可先 await 一次 Countdown::new(1) 模拟异步边界）")
    }
}

/// 使用 `AsyncResolver` 批量解析主机名，找不到的主机填充 `fallback`。
pub async fn resolve_or_fallback<R: AsyncResolver>(
    resolver: &R,
    hosts: &[&str],
    fallback: &str,
) -> Vec<String> {
    let _ = (resolver, hosts, fallback);
    todo!("依次调用 resolver.resolve，未命中时使用 fallback")
}
