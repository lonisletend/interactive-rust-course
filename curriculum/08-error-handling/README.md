# 第 08 课：工业级错误处理（Error Handling）

> 预计学习时长：50 分钟 ｜ Rust 2024 Edition ｜ 依赖：`thiserror = "2"`, `anyhow = "1"`

## 学习目标

1. 建立清晰边界：区分**不可恢复错误（`panic!`）**与**可恢复错误（`Result<T, E>`）**。
2. 理解 `?` 运算符的底层机制：早返回 + 自动调用 `From::from` 完成异构错误类型收敛。
3. 掌握自定义错误类型设计（`Display` + `std::error::Error` + `source()`），并熟练使用 **`thiserror`** 消除样板代码。
4. 践行 Rust 生态黄金法则：**库代码用 `thiserror` 定义结构化错误，应用/服务入口用 `anyhow` 附加业务上下文（`.context()` / `.with_context()`）**。

---

## 跨语言心智模型对照

| 概念 | C++ / Java / Python | Go | Rust (2024) |
| :--- | :--- | :--- | :--- |
| 错误模型 | 异常（`try / catch / throw`），控制流隐式跳转 | 多返回值 `(val, err)`，需手动 `if err != nil` | **`Result<T, E>` 代数类型**，编译期强制检查（`#[must_use]`） |
| 错误传播 | 自动沿调用栈冒泡，签名可能不体现 | 手写大量 `if err != nil { return ..., err }` | **`?` 运算符**：一行完成早返回与 `From` 类型转换，路径清晰可见 |
| 错误链与包装 | `Throwable.getCause()` / `raise ... from` | `fmt.Errorf("...: %w", err)` + `errors.Is/As` | `std::error::Error::source()` + **`thiserror`**（库）/ **`anyhow::Context`**（应用） |
| 不可恢复崩溃 | 未捕获异常导致进程退出 | `panic` / `recover` | `panic!`（仅用于程序 Bug / 违反不变量，绝不作常规控制流） |

---

## 核心概念精讲

### 1. `panic!` vs `Result<T, E>`

- **`panic!`**：表示程序内部逻辑 Bug 或无法继续的契约破坏（如数组越界、锁中毒后无法恢复、测试断言失败）。
- **`Result<T, E>`**：表示可预见的外部或业务失败（文件不存在、网络超时、用户输入格式错误、端口非法）。任何外部输入都不应触发 `panic!`！

### 2. `?` 运算符与 `From` 自动转换

当函数返回 `Result<T, MyError>` 时，写下 `let text = std::fs::read_to_string(path)?;` 实质上等价于：

```rust
let text = match std::fs::read_to_string(path) {
    Ok(v) => v,
    Err(e) => return Err(From::from(e)), // 关键：自动调用 From<io::Error> for MyError
};
```

如果上游返回的是 `Option<T>`，而当前函数返回 `Result<T, E>`，用 `.ok_or(err)` 或惰性的 `.ok_or_else(|| ...)` 衔接后再加 `?`。

### 3. 库错误设计：`thiserror`

在编写库（Library / 业务核心模块）时，调用方往往需要根据**具体错误变体**决定重试、降级还是提示用户。因此应定义精确的 `enum` 错误类型。用 `thiserror` 只需声明式标注：

```rust
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("读取配置文件失败: {0}")]
    Io(#[from] std::io::Error), // 自动生成 From<io::Error> 和 Error::source()

    #[error("第 {line} 行格式错误: {content}")]
    InvalidFormat { line: usize, content: String },

    #[error("无效端口号 '{raw}'")]
    InvalidPort {
        raw: String,
        #[source] // 保留底层 ParseIntError 形成错误链，但不要求自动 From
        source: std::num::ParseIntError,
    },
}
```

- `#[from]`：同时做两件事——生成 `impl From<Inner> for MyError`，并将其设为 `Error::source()`。
- `#[source]`：仅设为 `Error::source()`，适合需要附带额外字段（如 `raw: String`）或同一底层错误对应多个变体的场景。

### 4. 应用错误上下文：`anyhow`

在 CLI 工具、Web 服务 `main` 或任务编排入口处，我们往往不关心怎么按变体 `match` 恢复，而是最关心**“到底在干哪一步、操作哪个文件/用户时出的错”**。此时用 `anyhow`：

```rust
use anyhow::{Context, Result};

fn boot(path: &std::path::Path) -> Result<()> {
    let cfg = load_config(path)
        .with_context(|| format!("启动阶段加载配置失败: {}", path.display()))?;
    println!("服务启动于 {}:{}", cfg.host, cfg.port);
    Ok(())
}
```

用 `{err:#}`（单行冒号串联）或 `{err:?}`（多行带 `Caused by:` 栈）打印 `anyhow::Error`，能一眼看清完整的业务上下文与底层根因！

---

## 常见坑点速查

1. **在公共库 API 里直接暴露 `anyhow::Error`**：会把错误类型全部擦除，下游调用者无法通过 `match` 做精准恢复。牢记：**库用 `thiserror`，应用用 `anyhow`**。
2. **用 `.context(format!("..."))` 替代 `.with_context(|| format!("..."))`**：`.context(...)` 是急切求值，哪怕成功路径（99.9% 的情况）也会白白分配 `String`！凡是需要 `format!` 拼接上下文的，一律用惰性的 `.with_context(|| ...)`。
3. **同一错误类型在两个变体上都写 `#[from]`**：会导致 Rust 报重复实现 `From<T>` 冲突（`E0119`）。此时改用 `#[source]` 并在调用处用 `.map_err(...)` 明确构造对应变体。

---

## 动手体验示例

```bash
cargo run --manifest-path curriculum/08-error-handling/examples/Cargo.toml
```

体验 `thiserror` 结构化错误定义、`?` 自动转换、`Error::source()` 错误链、`anyhow::Context` 业务上下文包装与 `{err:#}` / `{err:?}` 展示差异。

## 延伸参考

- [The Rust Programming Language - Ch.9 Error Handling](https://doc.rust-lang.org/stable/book/ch09-00-error-handling.html)
- [thiserror 文档](https://docs.rs/thiserror/latest/thiserror/)
- [anyhow 文档](https://docs.rs/anyhow/latest/anyhow/)
