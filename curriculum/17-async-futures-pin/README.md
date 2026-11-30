# 第 17 课：异步原理、`Future` 与 `Pin`（Async, Future & Pin）

> 预计学习时长：55 分钟 ｜ Rust 2024 Edition ｜ 依赖：纯标准库

## 学习目标

1. 彻底理解 Rust `async/await` 的零成本本质：**编译器将 `async fn` 转换为实现 `std::future::Future` 的有限状态机 `enum`**，而非分配协程栈。
2. 掌握 Rust 异步的**拉取（Pull-based / Lazy）模型**：理解 `Future::poll`、`Poll::Pending` / `Poll::Ready`、`Context` 与 `Waker` 的协作机制。
3. 能够仅用标准库手写一个极简单线程 `block_on` 执行器（通过 `std::task::Wake` + `thread::park/unpark` 实现无忙等唤醒）。
4. 建立 `Pin<P>` 与 `Unpin` 的核心直觉：理解自引用状态机为何不能在开始轮询后移动内存地址，以及何时使用 `std::pin::pin!` 与 `Box::pin`。
5. 掌握 Rust 2024 现代异步语法：**原生 Trait 中的 `async fn`（AFIT）** 与 **Rust 2024 异步闭包（`async || {}` / `AsyncFn`）**。

---

## 跨语言心智模型对照

| 概念 | Go (`goroutine`) | JS (`Promise`) / Python (`asyncio`) | C++20 (`coroutine`) | Rust (2024) |
| :--- | :--- | :--- | :--- | :--- |
| 启动时机 | `go f()` 立即调度执行（推模型） | JS `Promise` 构造即执行；Python 协程需 `create_task`/事件循环驱动 | 取决于 promise_type（常见挂起） | **严格惰性（Pull-based）**：调用 `async fn` 只构造状态机，不 `.await` 或 `poll` 一行代码都不会执行 |
| 运行时 | 语言内置 M:N 调度器与可增长栈 | 内置单线程事件循环 + 堆分配 Promise/Frame | 无内置运行时，默认堆分配协程帧 | **语言标准库只定义 `Future` Trait，运行时可插拔**（Tokio / smol / embassy） |
| 取消语义 | 需显式传 `context.Context` 协作取消 | JS `AbortController`；Python `task.cancel()` 抛 `CancelledError` | 销毁 `coroutine_handle` | **Drop 即取消**：丢弃未完成的 `Future` 立即在当前 `.await` 点终止并运行析构 |
| 内存模型 | 有栈协程（独立协程栈） | 堆分配状态对象 + GC | 无栈协程（通常堆分配） | **无栈零成本状态机**：大小在编译期确定，可直接在栈上 `pin!` |

---

## 核心概念精讲

### 1. `async/await` 的本质：编译期状态机

当你写下一个 `async fn`：

```rust
async fn fetch_and_sum(a: i32, b: i32) -> i32 {
    let x = step_one(a).await;
    let y = step_two(b).await;
    x + y
}
```

Rust 编译器会把它**脱糖**为一个匿名 `enum` 状态机（每个 `.await` 就是一个挂起点）：

```text
State0 (初始，保存参数 a, b)
  └── poll() -> 推进 step_one(a)，若 Pending 则转入 State1 并挂起
State1 (等待 step_one，保存 b 与 step_one 的子 Future)
  └── poll() -> step_one 就绪得到 x，推进 step_two(b)，若 Pending 转入 State2
State2 (等待 step_two，保存 x 与 step_two 的子 Future)
  └── poll() -> step_two 就绪得到 y，返回 Poll::Ready(x + y)，转入 Done
```

正因为如此，**跨越 `.await` 点存活的局部变量都成为了这个状态机 `enum` 的字段**——状态机的大小取决于所有状态变体中最大的那一个。

### 2. `std::future::Future`、`Poll` 与 `Waker`

标准库中 `Future` 的完整定义极其精炼：

```rust
pub trait Future {
    type Output;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>;
}
```

驱动一个 `Future` 的完整闭环只有三步：
1. **Executor（执行器）** 创建一个携带 `Waker` 的 `Context`，调用 `future.poll(&mut cx)`。
2. 如果数据尚未就绪（例如 Socket 缓冲区为空、定时器未到期），底层 **Leaf Future** 克隆保存 `cx.waker().clone()` 注册给 Reactor（epoll/kqueue/io_uring 或后台线程），然后返回 `Poll::Pending`。
3. 当事件就绪时，Reactor 调用 `waker.wake()` 通知执行器：“这个任务可以继续推进了”，执行器才会再次 `poll()`——**全程零忙等（Busy-Loop）**。

> **重要约定**：手动实现 `Future` 时，如果返回 `Poll::Pending`，**必须确保未来有某个地方会调用 `cx.waker().wake()`（或 `wake_by_ref()`）**，否则该任务会永久挂起（死锁）！

### 3. 为什么需要 `Pin<P>` 与 `Unpin`？

考虑下面这段完全合法的 `async` 块：

```rust
async {
    let data = String::from("hello");
    let slice: &str = &data; // 指向同状态机内另一个字段 data！
    some_async_op().await;   // 跨越 .await 点，data 和 slice 同时保存在状态机中
    println!("{slice}");
}
```

一旦开始 `poll`，这个匿名状态机就变成了一个**自引用结构体（Self-Referential Struct）**：字段 `slice` 存着指向同结构体内 `data` 的地址。如果此时允许用 `std::mem::swap` 或 `let moved = fut;` 把整个状态机搬到另一块内存，原来的 `slice` 就会变成**悬垂指针（UB）**！

Rust 用类型系统给出了零开销解法：
- **`Pin<P>`**（如 `Pin<&mut T>`、`Pin<Box<T>>`）：一种指针包装器，**承诺一旦目标 `T` 是 `!Unpin` 的，就再也不会暴露普通的 `&mut T`**（拿不到 `&mut T`，就无法调用 `mem::swap` / `mem::replace` 移走它）。
- **`Unpin`**：一个自动 Trait（Auto Trait）。**绝大多数普通类型（`i32`、`String`、`Vec<T>`、不带 `PhantomPinned` 的普通结构体）默认都是 `Unpin` 的**——对 `Unpin` 类型，`Pin<&mut T>` 允许通过 `pin.get_mut()` 自由取回 `&mut T`。只有编译器生成的 `async` 状态机或包含 `PhantomPinned` 的类型才是 `!Unpin`。
- **两种安全固定方式（零 `unsafe`）**：
  - 栈上固定：`let mut fut = std::pin::pin!(my_future);`（Rust 1.68+，2024 首选，零堆分配）。
  - 堆上固定：`let fut: Pin<Box<dyn Future<Output = i32>>> = Box::pin(my_future);`（需要异构集合或跨函数返回 Trait 对象时使用）。

### 4. Rust 2024 现代异步特性：AFIT 与 `async` 闭包

1. **原生 Trait `async fn`（AFIT）**：
   过去在 Trait 里写异步方法必须引入 `#[async_trait]` 宏并强制堆分配 `Box::pin`。现在可以直接写：
   ```rust
   pub trait AsyncResolver {
       async fn resolve(&self, host: &str) -> Option<String>;
   }
   ```
   > **工程提示**：如果该 Trait 需要配合多线程运行时（如 `tokio::spawn`）要求返回的 Future 实现 `Send`，可以在接口需要时写成 `fn resolve(&self, host: &str) -> impl Future<Output = Option<String>> + Send;` 来显式附加 `+ Send` 约束。

2. **Rust 2024 `async` 闭包（`AsyncFn` / `AsyncFnMut` / `AsyncFnOnce`）**：
   Rust 2024 正式稳定了异步闭包语法 `async |x| { ... }` 与 `AsyncFn*` Trait 家族（已进入 2024 Prelude）。相比旧写法 `|x| async move { ... }`，真正的 `async` 闭包允许返回的 Future **借用闭包自身捕获的环境**，高阶异步函数签名也无比清爽：
   ```rust
   async fn map_async<F>(items: &[i32], f: F) -> Vec<i32>
   where
       F: AsyncFn(i32) -> i32,
   {
       let mut out = Vec::with_capacity(items.len());
       for &item in items {
           out.push(f(item).await);
       }
       out
   }
   ```

---

## 常见坑点速查

1. **忘记 `.await`**：调用 `do_something_async()` 只会构造一个 `Future` 并立即丢弃，里面的代码**一行都不会运行**（编译器会发出 `unused implementer of Future that must be used` 告警）。
2. **返回 `Poll::Pending` 却忘记注册/唤醒 `Waker`**：执行器把任务挂起后再也不会被唤醒，导致程序永久卡死。
3. **在 `Poll::Ready` 之后再次 `poll` 同一个 `Future`**：标准库约定 `Future` 一旦返回 `Poll::Ready`，再次调用 `poll` 可能 panic（`async fn must not be polled after it returned Poll::Ready`）。
4. **混淆 `Pin` 与不可变**：`Pin<&mut T>` 仍然允许修改 `T` 的内部字段（前提是不把整个 `T` 从内存中移走）；对 `Unpin` 类型，直接 `self.get_mut()` 就能获得 `&mut T`。

---

## 动手体验示例

```bash
cargo run --manifest-path curriculum/17-async-futures-pin/examples/Cargo.toml
```

观察程序如何仅用标准库 `block_on` 驱动手写 `CountdownFuture`、后台线程唤醒、`std::pin::pin!` 以及 Rust 2024 `async` 闭包与 Trait `async fn`。

## 延伸参考

- [The Rust Programming Language - Ch.17 Fundamentals of Asynchronous Programming](https://doc.rust-lang.org/stable/book/ch17-00-async-await.html)
- [Rust Asynchronous Programming Book](https://rust-lang.github.io/async-book/)
- [Rust 2024 Edition Guide - Async Closures](https://doc.rust-lang.org/edition-guide/rust-2024/async-closures.html)
