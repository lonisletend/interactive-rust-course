# 第 00 课真实项目源码精读指南

## 检索目标（用于关联的本地 Rust 仓库）

在关联仓库中挑选 1~2 个最干净的入口文件（如 `src/lib.rs` 模块树声明）或小型工具函数，观察：
1. `lib.rs` 如何通过 `pub mod`、`mod`、`pub use` 组织整个 crate 的模块边界与对外导出。
2. 函数签名风格（参数与返回值显式类型、尾表达式返回）。
3. `for ... in ...`、`..=` 闭区间以及 `format!` / `println!` / `eprintln!` 的真实写法。

## 推荐 `rg` 检索模式

```bash
rg -n "^(pub )?mod [a-z_]+;" --type rust
rg -n "^(pub )?use (crate|super)::" --type rust
rg -n "\.\.=" --type rust
rg -n "format!\(" --type rust
```

## 黑盒降噪提示

- 第 00 课仅聚焦最基础语法。如果真实代码中出现 `&'a str`、`Result<T, E>`、`?`、`#[derive(...)]`、`async fn`，请明确告诉学习者：“这些分别会在后续第 03 / 08 / 10 / 17 / 22 课专门讲，今天先当作语法黑盒，只看函数骨架、模块导入与基础控制流。”

## 兜底赏析片段（未关联仓库或无匹配时使用）

**来源：典型 Rust Library Crate 的 `src/lib.rs` 模块组织与公开门面（Facade）**

```rust
//! 迷你日志格式库（//! 是模块/Crate 级文档注释）

mod internal; // 私有实现细节模块，外部调用者不可见

pub mod config; // 公开子模块

// 用 `pub use` 将深层类型的常用入口重导出到 crate 根，简化外部 `use` 路径
pub use crate::config::LogLevel;

/// 格式化带标签的日志行（/// 是函数级文档注释）
pub fn format_line(level: &str, msg: &str) -> String {
    format!("[{level}] {msg}")
}
```

**解读要点**：
- Rust 用 `mod`（私有）+ `pub mod`（公开）+ `pub use`（门面重导出）三板斧管理 API 边界，无需 C++ 的头文件 `.h`/`.cpp` 分离。
- `//!` 为整个 crate/模块写文档，`///` 为紧随其后的项写文档，这是几乎所有高质量开源 Rust 项目的标配。
