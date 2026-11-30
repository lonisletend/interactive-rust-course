# 第 17 课概念微测验（供 Skill 交互提问使用，严禁提前展示参考解析）

## 题 1：惰性 Future 与 JS Promise 的根本差异

下面代码在终端会打印出什么？为什么？

```rust
async fn greet() {
    println!("Hello from async!");
}

fn main() {
    let _fut = greet();
    println!("Main finished.");
}
```

> 参考解析：
> 只会打印 `Main finished.`，**不会打印 `Hello from async!`**（并且编译器会警告 `unused implementer of Future`）。
> Rust 的 `Future` 是**惰性拉取模型（Pull-based）**：调用 `greet()` 仅仅构造了状态机实例，只有在执行器对它调用 `poll`（或通过 `.await` 驱动）时，函数体才会真正开始执行。这与 JavaScript 中 `new Promise(...)` 构造即立即执行（推模型）截然不同。

---

## 题 2：为什么手写 `block_on` 使用 `thread::park` / `unpark` 不会丢唤醒？

假设一个自定义 `Future` 在 `poll()` 里**同步调用**了 `cx.waker().wake_by_ref()`，然后紧接着返回 `Poll::Pending`。我们的 `block_on` 在收到 `Poll::Pending` 后才调用 `std::thread::park()`。这里会因为“先 `unpark`、后 `park`”而永久卡死吗？

> 参考解析：
> **不会卡死！** `std::thread::Thread` 的 `park` / `unpark` 内部维护了一个容量为 1 的二元令牌（permit）：
> - 先调用 `unpark()` 会把该线程的令牌置为可用；
> - 随后调用 `park()` 看到令牌可用，会立即消费令牌并返回，不会进入睡眠。
> 同样地，即使后台线程在 `poll()` 返回与主线程调用 `park()` 之间的瞬间抢先调用了 `unpark()`，令牌机制也保证了**绝不会丢失唤醒（Lost Wakeup）**。

---

## 题 3：`Pin<&mut T>` 究竟禁止了什么操作？

以下关于 `Pin` 与 `Unpin` 的说法，哪一项是**正确**的？
A. 只要被 `Pin<&mut T>` 包裹，就永远不能修改 `T` 内部的任何字段。
B. `Pin` 会把数据强制分配到堆上，防止栈帧移动。
C. 对于 `!Unpin` 的类型，`Pin<&mut T>` 禁止安全代码获取普通 `&mut T`，从而防止通过 `mem::swap`/`mem::replace` 移动其内存地址。
D. 所有 Rust 结构体默认都是 `!Unpin` 的，必须手动 `impl Unpin`。

> 参考解析：
> 正确答案是 **C**。
> - A 错：`Pin` 禁止的是“把值从当前内存地址移走”，而不是禁止内部字段变更（例如状态机在 `poll` 期间会不断修改内部状态和计数器）。
> - B 错：`std::pin::pin!` 完全可以在**栈上**完成固定，无需堆分配。
> - D 错：恰恰相反，`Unpin` 是自动 Trait，绝大多数普通类型默认实现 `Unpin`；只有包含 `PhantomPinned` 或编译器生成的自引用 `async` 状态机才是 `!Unpin`。

---

## 题 4：Rust 2024 `async` 闭包（`AsyncFn`）解决了什么痛点？

相比旧版本中常用的 `F: Fn(i32) -> Fut, Fut: Future<Output = i32>` 泛型约束，Rust 2024 的 `F: AsyncFn(i32) -> i32` 带来哪两个核心优势？

> 参考解析：
> 1. **支持返回借用自闭包环境的 Future**：旧的 `Fn` 签名无法表达“返回的 `Fut` 的生命周期借用了闭包自身捕获的变量”（需要高阶生命周期技巧甚至做不到）；而 `AsyncFn` 原生支持在异步块内借用闭包捕获的不可变/可变状态。
> 2. **签名大幅简化**：调用方无需再额外引入关联泛型参数 `Fut`，直接写 `async |x| ...` 即可，表达力与同步 `Fn` 保持一致。
