# 第 08 课概念微测验（供 Skill 交互提问使用，严禁提前展示参考解析）

## 题 1：`?` 运算符与 `From` Trait 的关系

假设 `fn load() -> Result<String, AppError>` 中写了 `let s = std::fs::read_to_string("a.txt")?;`，为什么这段代码有时能编译通过，有时会报 `E0277: '?' couldn't convert the error to AppError`？

> 参考解析：
> `?` 在遇到 `Err(e)` 时，会自动插入 `return Err(From::from(e))`。只有当目标错误类型实现了 `From<std::io::Error> for AppError`（例如手写 `impl From`，或用 `thiserror` 的 `#[from]` 派生，或返回类型本身就是支持任意 `Error` 转换的 `anyhow::Error` / `Box<dyn Error>`）时，才能通过编译；否则编译器会报 `E0277`。

---

## 题 2：什么时候用 `thiserror`，什么时候用 `anyhow`？

如果你正在开发一个被公司多个微服务共用的数据库 SDK（library crate），它的公共函数返回 `anyhow::Result<Row>` 是否合适？为什么？

> 参考解析：
> **不合适**。`anyhow::Error` 会将具体错误类型擦除为动态错误对象，导致 SDK 调用方无法在编译期穷尽 `match` 区分“连接超时（可重试）”与“主键冲突（不可重试）”等不同业务场景，只能依赖易碎的运行时 `downcast_ref` 或字符串匹配。
> 最佳实践是：**库 crate 用 `thiserror` 暴露精确的枚举错误类型**；而调用该 SDK 的**微服务二进制入口（application）用 `anyhow::Result`** 汇聚各路错误并附加 `.with_context(...)` 上下文。

---

## 题 3：`.context(format!(...))` 与 `.with_context(|| format!(...))` 的区别

下面两行在“没有发生错误（返回 `Ok`）”的热路径上有什么区别？

```rust
let a = load(path).context(format!("failed to load {}", path.display()))?;
let b = load(path).with_context(|| format!("failed to load {}", path.display()))?;
```

> 参考解析：
> - 第一行 `.context(format!(...))` 是**急切求值**：即使 `load(path)` 每次都成功，也依然先执行 `format!` 在堆上分配 `String`，随后立即丢弃。
> - 第二行 `.with_context(|| format!(...))` 是**惰性求值**：只有真正返回 `Err` 时才会执行闭包构造上下文字符串。
> 因此静态字面量（如 `.context("invalid header")`）可用 `.context`，凡是动态 `format!` 一律用 `.with_context`。

---

## 题 4：`thiserror` 中 `#[from]` 和 `#[source]` 有何区别？

如果一个错误枚举有两个变体都需要包裹 `std::io::Error`（例如 `ReadConfig` 和 `WriteCache`），能否在两个变体上同时标 `#[from]`？应该怎么写？

> 参考解析：
> **不能同时标 `#[from]`**。因为 `#[from]` 会为该枚举生成 `impl From<std::io::Error> for MyError`，标注两次会导致同一个 Trait 被重复实现（编译错误 `E0119`），编译器也不知道 `?` 应该转成哪个变体。
> 正确做法是在两个变体上改用 `#[source]`（保留错误链，不自动生成 `From`），并在调用点用 `.map_err(|source| MyError::ReadConfig { path, source })?` 显式构造。
