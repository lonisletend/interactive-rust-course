# 第 12 课真实项目源码精读指南

## 检索目标（用于关联的本地 Rust 仓库）

在关联仓库中观察成熟的 Rust 工程组织与测试基础设施：
1. 根目录 `Cargo.toml` 的 `[workspace]`、`[workspace.dependencies]`、`[workspace.lints]` 配置。
2. `#[cfg(test)] mod tests` 单元测试、`tests/` 集成测试与 `///` 文档注释中的 Doctest。
3. `[features]` 条件编译（`#[cfg(feature = "...")]`、`cfg!(feature = "...")`）与 `pub(crate)` 内部可见性边界控制。

## 推荐 `rg` 检索模式

```bash
rg -n "\[workspace" Cargo.toml
rg -n "#\[cfg\(feature =" --type rust
rg -n "#\[should_panic" --type rust
rg -n "pub\(crate\)" --type rust
```

## 黑盒降噪提示

- 如果看到 `#[tokio::test]` 或 `proptest!` / `criterion`，告知学习者那是异步测试（第 18 课）、基于属性的随机测试与基准性能测试框架，今天先聚焦标准库 `#[test]`、Doctest 与 Cargo Feature 机制。

## 兜底赏析片段（未关联仓库或无匹配时使用）

**来源：多 Crate Workspace 配置与 `#[cfg(feature = "...")]` + Doctest 工程模板**

```toml
# 根目录 Cargo.toml
[workspace]
resolver = "3"
members = ["crates/core", "crates/cli"]

[workspace.package]
edition = "2024"
license = "MIT OR Apache-2.0"

[workspace.dependencies]
thiserror = "2"
anyhow = "1"

[workspace.lints.clippy]
all = { level = "warn", priority = -1 }
unwrap_used = "warn"
```

```rust
// crates/core/src/lib.rs
/// 计算两数饱和加法，防止整数溢出回绕。
///
/// # Examples
///
/// ```
/// assert_eq!(my_core::safe_add(u32::MAX, 10), u32::MAX);
/// ```
pub fn safe_add(a: u32, b: u32) -> u32 {
    a.saturating_add(b)
}

#[cfg(feature = "metrics")]
pub fn emit_counter(name: &str, value: u64) {
    // 仅在启用 metrics 特性时编译上报逻辑，默认零开销
    eprintln!("[metric] {name}={value}");
}
```

**解读要点**：
- `[workspace.dependencies]` 与 `[workspace.lints]` 让整个仓库下所有子 crate 统一依赖版本和 Clippy 规则，只需在子 crate 的 `Cargo.toml` 中写 `thiserror.workspace = true` 和 `[lints] workspace = true`。
- `#[cfg(feature = "metrics")]` 遵循可加性原则：关闭时零编译/运行开销，开启时平滑新增能力，不影响原有 API。
