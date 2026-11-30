# 第 21 课真实项目源码精读指南

## 检索目标（用于关联的本地 Rust 仓库）

在关联仓库中寻找真实工程中“克制而高价值”的声明宏用法：
1. 用 `macro_rules!` 批量为多种数值类型/集合类型实现同一 trait 的样板消除宏。
2. 带有 `@internal` 内部规则或 TT Muncher 递归展开的宏。
3. 使用 `#[macro_export]` 与 `$crate::` 保证跨 crate 路径安全的公共宏。

## 推荐 `rg` 检索模式

```bash
rg -n "macro_rules!" --type rust
rg -n "#\[macro_export\]" --type rust
rg -n "\$crate::" --type rust
```

## 黑盒降噪提示

- 如果看到非常庞大的嵌套 `macro_rules!`（例如 `tokio::select!` 或 `serde_json::json!`），不必逐行手动展开全部 `@internal` 分支，优先阅读最顶层入口分支和文档注释，理解它如何把复杂 DSL 拆分成“入口规则 + 递归累加器”。
- 若需要观察复杂宏实际展开后的 Rust 代码，可在工具链中安装 `cargo-expand` 并运行 `cargo expand` 查看。

## 兜底赏析片段（未关联仓库或无匹配时使用）

**来源：Rust 标准库风格 — 批量为原生整数类型实现 Trait 与 `vec!` 的编译期展开思路**

```rust
/// 为多个无符号整数类型批量实现同一个 Trait，消除重复的 impl 样板代码
pub trait ByteSize {
    fn byte_len(self) -> usize;
}

macro_rules! impl_byte_size {
    ( $( $t:ty ),+ $(,)? ) => {
        $(
            impl ByteSize for $t {
                #[inline]
                fn byte_len(self) -> usize {
                    ::core::mem::size_of::<$t>()
                }
            }
        )+
    };
}

impl_byte_size!(u8, u16, u32, u64, u128, usize);
```

**解读要点**：
- Rust 标准库中大量基础 trait（如 `Add`、`From`、`Display` 对 `i8..i128` 的实现）正是通过这种简短的局部 `macro_rules!` 生成的，既没有运行期开销，又避免了手工复制粘贴 12 份几乎一样的 `impl` 块。
- 注意 `$( $t:ty ),+ $(,)?` 中的 `+` 表示至少传入一个类型，`$(,)?` 允许末尾逗号，内部用 `::core::mem::size_of` 避免路径污染。
