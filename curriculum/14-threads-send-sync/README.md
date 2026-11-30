# 第 14 课：多线程并发基础与 `Send`/`Sync`（Threads, Scoped Threads & `Send`/`Sync`）

> 预计学习时长：50 分钟 ｜ Rust 2024 Edition ｜ 依赖：纯标准库

## 学习目标

1. 掌握 `std::thread::spawn`、`move` 闭包与 `JoinHandle::join()` 的基本线程模型，理解子线程 panic 如何作为 `Result` 被隔离捕获。
2. 熟练运用 **`std::thread::scope`（作用域线程）** 在多线程中安全地**零拷贝借用栈上局部变量**，彻底摆脱不必要的 `Arc` 与 `.clone()`。
3. 从第一性原理吃透 **`Send`** 与 **`Sync`** 这两个自动标记 Trait（Marker Traits），牢记核心等价定理：**`T: Sync ⟺ &T: Send`**。
4. 理解 Rust“无畏并发（Fearless Concurrency）”的编译期本质：数据竞争（Data Race）是如何被所有权与 `Send`/`Sync` 联手在编译期根除的。

---

## 跨语言心智模型对照

| 概念 | C++ | Go | Java / Python | Rust (2024) |
| :--- | :--- | :--- | :--- | :--- |
| 线程模型 | `std::thread`（1:1 OS 线程） | Goroutine（M:N 轻量协程） | Java 线程（1:1 / 虚拟线程）；Python 受 GIL 限制 | **`std::thread`**：1:1 OS 线程，无内置运行时开销（异步 M:N 留给第 18 课 Tokio） |
| 借用局部栈变量 | 极易悬垂指针（需手动保证生命周期或 `std::jthread`） | 闭包直接捕获，逃逸分析自动挪到堆上（依赖 GC） | 对象本就在堆上 | `thread::spawn` 强制 `'static`；**`thread::scope`** 编译期证明子线程先于栈帧销毁，零堆分配借用！ |
| 数据竞争防护 | 运行期 TSAN 检测（默认无保护，UB） | `go test -race` 运行期检测 | 运行期靠自律加锁（易漏锁） | **编译期铁律**：不满足 `Send`/`Sync` 或别名可变性冲突直接拒绝编译 |
| 线程崩溃传播 | 未捕获异常直接 `std::terminate` 杀进程 | 未 `recover` 的 panic 杀掉整个进程 | 线程死亡，主线程难察觉 | 子线程 panic 仅终止该线程，主线程在 `handle.join()` 中收到 `Err(...)` |

---

## 核心概念精讲

### 1. `std::thread::spawn` 为什么要求 `F: Send + 'static`？

查看标准库签名：
```rust
pub fn spawn<F, T>(f: F) -> JoinHandle<T>
where
    F: FnOnce() -> T + Send + 'static,
    T: Send + 'static,
```
两个约束各自守护一条生命线：
- **`'static`**：新线程可能活得比启动它的父函数更久（甚至活到 `main` 结束），因此闭包**不能借用局部栈变量**——必须通过 `move` 把拥有所有权的数据（如 `String`、`Vec`、`Arc`）移入线程。
- **`Send`**：闭包捕获的所有数据都要跨越线程边界移交，因此它们必须能安全地转移到另一个线程。

### 2. `std::thread::scope`：零拷贝借用栈数据的现代利器

现实开发中，很多并发任务属于 **Fork-Join（分治汇总）** 模式：主线程把一块切片拆给几个工作线程并行处理，等全部完成后再继续。此时强迫把数据塞进 `Arc` 或 `.clone()` 纯属浪费。

`std::thread::scope` 提供了结构化并发保证：**所有在 `scope` 内创建的子线程，必定在 `scope` 函数返回之前全部 join 结束**。因此编译器确信子线程绝不会活过外层栈变量，允许你：
- 多线程直接共享借用 `&[T]`（只需 `T: Sync`）；
- 通过 `chunks_mut()` 将 `&mut [T]` 切分为**互不重叠的可变切片**，分给各线程并行原地修改（只需 `T: Send`，**连锁都不用加！**）。

### 3. `Send` 与 `Sync` 的本质

`Send` 和 `Sync` 是标准库 `std::marker` 中**没有任何方法**的两个标记 Trait（而且是 `auto trait`，只要结构体所有字段都满足，编译器就自动为该结构体实现它们）：

- **`T: Send`**：`T` 的**所有权**可以安全地从一个线程**转移**到另一个线程。
  - 几乎所有基础类型和容器（`i32`、`String`、`Vec<T>`、`Box<T>`、`Arc<T>`、`Mutex<T>`）在内部 `T` 满足条件时都是 `Send`。
  - **典型反例（`!Send`）**：
    - `Rc<T>`：非原子引用计数，若跨线程同时 clone/drop 会破坏计数器导致 UAF。
    - `MutexGuard<'_, T>`：很多操作系统（如 POSIX pthread）要求“谁加锁谁解锁”，不能把锁守卫挪到另一线程释放。
- **`T: Sync`**：多个线程可以同时持有不可变引用 `&T` 而不会引发数据竞争。
  - **黄金等价定理**：**`T: Sync` 当且仅当 `&T: Send`**。
  - **典型反例（`!Sync`）**：
    - `Cell<T>` 与 `RefCell<T>`：虽然它们**是 `Send`**（把整只 `RefCell` 独占移交给另一个线程没问题），但它们**不是 `Sync`**（因为内部可变性没有加锁或原子保护，多线程同时通过 `&RefCell` 修改会造成数据竞争！）。
    - `Rc<T>`：既非 `Send` 也非 `Sync`。

### 4. 快速对照表：常见标准库类型的 `Send` / `Sync`

| 类型 | `Send`? | `Sync`? | 原因一句话总结 |
| :--- | :---: | :---: | :--- |
| `i32` / `String` / `Vec<T>`（`T: Send/Sync`） | ✅ | ✅ | 独占所有权，只读共享无内部可变性 |
| `Rc<T>` | ❌ | ❌ | 非原子引用计数 |
| `Arc<T>`（需 `T: Send + Sync`） | ✅ | ✅ | 原子引用计数；任何持有者都可能是最后释放者，故需 `T: Send + Sync` |
| `Cell<T>` / `RefCell<T>`（`T: Send`） | ✅ | ❌ | 移交所有权安全，但无锁内部可变性不可多线程共享引用 |
| `Mutex<T>`（只需 `T: Send`！） | ✅ | ✅ | 锁把并发访问串行化，因此即使 `T` 不是 `Sync`（如 `RefCell`），`Mutex<T>` 也是 `Sync`！ |
| `RwLock<T>`（需 `T: Send + Sync`） | ✅ | ✅ | 允许多个读线程同时拿到 `&T`，故要求 `T: Sync` |

> **细品表格最后两行**：`Mutex<T>: Sync` 只需要 `T: Send`（不需要 `T: Sync`），而 `RwLock<T>: Sync` 需要 `T: Send + Sync`！这是因为 `Mutex` 保证同一时刻只有一个线程能访问 `T`，而 `RwLock` 允许多个线程并发读取 `&T`。这正是 Rust 类型系统严密之美的绝佳例证。

---

## 常见坑点速查

1. **忘记给 `thread::spawn` 的闭包加 `move`**：编译器报 `E0373: closure may outlive the current function, but it borrows ...`。记住：`thread::spawn` 几乎总是配 `move || { ... }`。
2. **主线程退出时不等待 `JoinHandle`**：在 Rust 中，`main` 函数一旦返回，所有尚未结束的后台 `spawn` 子线程会被操作系统直接强制终止。需要结果的线程务必保留 `JoinHandle` 并调用 `.join()`，或者优先使用自动 join 的 `thread::scope`。
3. **在 `thread::scope` 里把 `chunks_mut` 分片给子线程却不小心捕获了整个 `mut data`**：在 `for chunk in data.chunks_mut(...)` 中，闭包应 `move` 单个 `chunk`，而不是引用外部整个切片。
4. **把“无数据竞争”误解为“无竞态条件/无死锁”**：Rust 在编译期 100% 消灭**数据竞争（Data Race，未定义行为）**，但**逻辑竞态条件（Race Condition，如执行顺序依赖）**与**死锁（Deadlock）**依然需要开发者合理设计并发协议。

---

## 动手体验示例

```bash
cargo run --manifest-path curriculum/14-threads-send-sync/examples/Cargo.toml
```

体验 `thread::spawn` 线程隔离与 panic 捕获、`thread::scope` 零拷贝读写分片，以及用泛型函数做编译期 `Send`/`Sync` 静态断言。

## 延伸参考

- [The Rust Programming Language - Ch.16.1 Using Threads & Ch.16.4 Extensible Concurrency with `Sync` and `Send`](https://doc.rust-lang.org/stable/book/ch16-00-concurrency.html)
- [Rust Atomics and Locks - Chapter 1: Basics of Rust Concurrency](https://marabos.nl/atomics/basics.html)
- [Rust 标准库文档 - `std::thread::scope`](https://doc.rust-lang.org/std/thread/fn.scope.html)
