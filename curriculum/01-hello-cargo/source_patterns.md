# 第 01 课真实项目源码精读指南

## 检索目标（用于关联的本地 Rust 仓库）

在关联仓库中优先查找 `Cargo.toml` 及干净的纯计算/配置初始化函数，观察：
1. `Cargo.toml` 中的 `edition`、workspace 配置与依赖声明方式。
2. 表达式风格赋值（`let x = if ... { ... } else { ... };`）与 `let` 变量遮蔽（如参数清洗/类型转换链）。
3. 显式溢出保护方法（`saturating_*` / `checked_*`）或带标签的 `'outer: loop`。

## 推荐 `rg` 检索模式

```bash
rg -n "let .* = if " --type rust
rg -n "(saturating_|checked_|wrapping_)" --type rust
rg -n "'[a-z_]+:\s*(loop|for|while)" --type rust
```

## 黑盒降噪提示

- 如果片段中出现 `?`、`Result`、`async`、泛型 `<T>` 或 `#[derive(...)]`，请明确告知学习者：“这些会在后续第 08 / 09 / 17 / 22 课专门讲，本课先当作语法黑盒，只聚焦表达式返回值、不可变性与显式溢出语义。”

## 兜底赏析片段（未关联仓库或无匹配时使用）

**来源：Rust 标准库 `core::num` 显式算术与表达式风格思路**

```rust
/// 计算指数退避重试等待时间（毫秒），用饱和运算避免位移/乘法溢出导致回绕成 0
pub fn backoff_millis(base_ms: u64, attempt: u32, max_ms: u64) -> u64 {
    let shift = attempt.min(16);
    let factor = 1u64 << shift;
    let candidate = base_ms.saturating_mul(factor);
    if candidate > max_ms { max_ms } else { candidate }
}
```

**解读要点**：
- 全部变量均不可变（无需 `mut`），数据沿 `attempt -> shift -> factor -> candidate` 单向流动。
- 用 `attempt.min(16)` 防移位溢出、用 `saturating_mul` 防乘法溢出——在生产级系统编程中，绝不靠“大概不会溢出”赌运气。
- 末尾 `if` 表达式直接作为函数返回值（无 `return` 和分号）。
