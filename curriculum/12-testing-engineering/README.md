# 第 12 课：测试、文档与工程化组织（Testing, Docs & Engineering）

> 预计学习时长：45 分钟 ｜ Rust 2024 Edition ｜ 依赖：纯标准库

## 学习目标

1. 掌握 Rust 原生三层测试体系：**单元测试（`#[cfg(test)]`）**、**集成测试（`tests/`）**与**文档测试（Doctest）**的职责分工与可见性边界。
2. 熟练使用 `#[should_panic(expected = "...")]`、返回 `Result<(), E>` 的测试函数以及常用 `cargo test` 过滤/调试参数。
3. 掌握 Cargo **`[features]`** 与条件编译（`#[cfg(feature = "...")]` / `cfg!(...)`），理解为什么 Feature 必须遵循**可加性（Additive）**设计原则。
4. 了解多 crate 工程组织（**Cargo Workspace**、可见性 `pub(crate)`）以及工业级 CI 标配：`cargo fmt --check` 与 `cargo clippy --all-targets -- -D warnings`。

---

## 跨语言心智模型对照

| 概念 | C++ | Go | Java / Python | Rust (2024) |
| :--- | :--- | :--- | :--- | :--- |
| 测试框架 | 需引入 GoogleTest / Catch2 | 内置 `go test`（`*_test.go`） | JUnit / pytest | **原生内置 `cargo test`**，零外部框架依赖，统一运行单元/集成/文档测试 |
| 文档代码示例 | 注释里手写，极易与代码脱节 | `Example*` 函数 | Javadoc / `doctest` | **`///` 代码块自动作为 Doctest 编译运行**，API 改动立即暴露过期文档 |
| 条件编译与特性开关 | `#ifdef` 宏（易产生组合爆炸） | `//go:build` 构建标签 | 运行时配置 / Feature Flag | **Cargo `[features]` + `#[cfg(...)]`**，编译期静态裁剪依赖与代码 |
| 多包工程（Monorepo） | CMake 子目录 | `go.work` | Maven/Gradle 多模块 | **Cargo Workspace**（共享单一 `Cargo.lock` 与 `target/`，统一依赖与 lints） |

---

## 核心概念精讲

### 1. Rust 三层测试体系

1. **单元测试（Unit Tests）**：
   写在源码文件底部的 `#[cfg(test)] mod tests { use super::*; ... }` 中。
   - **可访问私有函数与私有字段**，适合测试内部算法细节。
   - 加了 `#[cfg(test)]` 后，正常 `cargo build --release` 完全不会编译测试代码，零产物体积开销。
2. **集成测试（Integration Tests）**：
   放在 crate 根目录 `tests/*.rs` 下。每个文件都会被编译为**独立的外部 crate**。
   - **只能访问 `pub` 公共 API**，从真实调用者视角验证对外契约。
3. **文档测试（Doctests）**：
   写在 `///` 文档注释的 ` ```rust ` 代码块中，`cargo test` 会自动提取并运行它们！
   - 常用属性：` ```no_run `（只编译不执行，适合网络/IO 示例）、` ```should_panic `、` ```compile_fail `（验证反例确实无法编译）。
   - 行首加 `# ` 可以隐藏模板样板代码（编译时执行，但 `cargo doc` 渲染的网页文档中隐藏）。

### 2. 现代测试写法：`#[should_panic]` 与 `Result` 测试

- **精准断言 panic**：尽量总是加上 `expected = "..."` 子串检查，避免因意外的数组越界/空指针而误通过！
  ```rust
  #[test]
  #[should_panic(expected = "divisor must not be zero")]
  fn test_zero_divisor() {
      divide_checked_or_panic(10, 0);
  }
  ```
- **返回 `Result` 的测试**：允许在测试函数内直接使用 `?` 传播错误，告别满屏 `.unwrap()`：
  ```rust
  #[test]
  fn test_slug_ok() -> Result<(), String> {
      let s = to_slug("Rust 2024!")?;
      assert_eq!(s, "rust-2024");
      Ok(())
  }
  ```
  （注意：返回 `Result` 的测试不能同时标记 `#[should_panic]`，若要测错误分支应断言 `assert!(res.is_err())`。）

### 3. 条件编译与 Cargo Features

在 `Cargo.toml` 中声明：
```toml
[features]
default = []
strict = []
```
代码中可通过两种方式检测：
- **属性宏 `#[cfg(feature = "strict")]`**：在编译期裁剪整个函数、模块、结构体字段或测试（未启用时代码甚至不参与类型检查）。
- **布尔宏 `cfg!(feature = "strict")`**：求值为编译期常量 `bool`，适合在函数体内做分支逻辑（两条分支都会做语法与类型检查，更安全！）。

**黄金原则：Feature 必须是可加性的（Additive）**！
在大型 Workspace 中，如果 crate A 依赖 `foo`（默认特性），crate B 依赖 `foo`（启用 `strict`），Cargo 会做 **Feature Unification（特性合并）**，统一以开启 `strict` 的方式编译 `foo`。因此开启一个 feature **绝不能破坏编译或移除已有公共 API**。

### 4. Cargo Workspace 与工程规范

多模块中大型项目（如 `core` 库 + `cli` 二进制 + `server` 服务）通常组织为 Workspace：
```toml
[workspace]
resolver = "3" # Rust 2024 默认使用 resolver 3
members = ["crates/app-core", "crates/app-cli"]

[workspace.dependencies]
thiserror = "2"
anyhow = "1"

[workspace.lints.clippy]
all = "warn"
```
日常提交与 CI 门禁三件套：
- `cargo fmt --all -- --check`：团队统一代码风格，杜绝无意义格式化争论。
- `cargo clippy --all-targets --all-features -- -D warnings`：将所有 Clippy 静态检查提升为编译错误。
- `cargo test --all-targets && cargo test --doc`：单元、集成、文档测试全绿。

---

## 常见坑点速查

1. **只写 `#[should_panic]` 而不写 `expected = "..."`**：假如函数内部还没写完留着 `todo!()`，或者半路发生了数组越界，`#[should_panic]` 也会**假绿通过**！务必指定 `expected`。
2. **忘了给单元测试模块加 `#[cfg(test)]`**：会导致测试函数与 `dev-dependencies` 混入正式构建甚至导致 `cargo build` 失败。
3. **设计互斥的 Cargo Feature**（如 `use-json` 和 `use-toml` 二选一且同时开启就报错）：一旦被 Cargo `--all-features` 或上游依赖合并触发，整个项目直接无法编译。

---

## 动手体验示例

```bash
# 默认模式运行
cargo run --manifest-path curriculum/12-testing-engineering/examples/Cargo.toml

# 启用 verbose feature 运行
cargo run --manifest-path curriculum/12-testing-engineering/examples/Cargo.toml --features verbose

# 运行示例中的内置单元测试
cargo test --manifest-path curriculum/12-testing-engineering/examples/Cargo.toml
```

体验 `#[cfg(feature = "...")]`、`cfg!(...)`、`pub(crate)` 模块可见性以及 `#[should_panic(expected = "...")]` 与 `Result` 单元测试。

## 延伸参考

- [The Rust Programming Language - Ch.11 Writing Automated Tests](https://doc.rust-lang.org/stable/book/ch11-00-testing.html)
- [The Cargo Book - Features](https://doc.rust-lang.org/cargo/reference/features.html)
- [The Cargo Book - Workspaces](https://doc.rust-lang.org/cargo/reference/workspaces.html)
