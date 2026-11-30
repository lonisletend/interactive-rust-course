# 第 05 课真实项目源码精读指南

## 检索目标（用于关联的本地 Rust 仓库）

在关联仓库中寻找带载荷的领域枚举与穷尽 `match` 分发（Rust 项目中最具代表性的设计）：
1. AST 节点、协议消息、状态机或命令定义的 `pub enum`。
2. 清晰的 `match` 块、`let Some(...) = ... else { ... }` 早返回模式。
3. `Option` 组合子链（`.as_deref()` / `.and_then()` / `.map()`）。

## 推荐 `rg` 检索模式

```bash
rg -n "^pub enum " --type rust
rg -n "let Some\(.+\) = .+ else \{" --type rust
rg -n "matches!\(" --type rust
```

## 黑盒降噪提示

- 如果 `enum` 上挂载了 `#[derive(Serialize, Deserialize)]` 或 `#[serde(tag = "...")]`，告知学习者那是第 22 课的序列化宏，今天只聚焦“如何用枚举表达互斥状态”和“`match` 如何保证穷尽处理”。

## 兜底赏析片段（未关联仓库或无匹配时使用）

**来源：网络客户端重连策略枚举与 `let ... else` 工程模式**

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RetryPolicy {
    Never,
    Fixed { delay_ms: u64, max_attempts: u32 },
    Exponential { base_ms: u64, max_ms: u64, max_attempts: u32 },
}

impl RetryPolicy {
    pub fn next_delay_ms(&self, attempt: u32) -> Option<u64> {
        match *self {
            RetryPolicy::Never => None,
            RetryPolicy::Fixed { delay_ms, max_attempts } if attempt < max_attempts => {
                Some(delay_ms)
            }
            RetryPolicy::Exponential { base_ms, max_ms, max_attempts }
                if attempt < max_attempts =>
            {
                let factor = 1u64.checked_shl(attempt.min(16)).unwrap_or(u64::MAX);
                Some(base_ms.saturating_mul(factor).min(max_ms))
            }
            _ => None,
        }
    }
}
```

**解读要点**：
- 对比用 4 个可空字段塞在一个 `RetryConfig` 结构体里，`enum` 让 `Never`、`Fixed`、`Exponential` 三种策略各自只携带真正有意义的参数。
- `next_delay_ms` 返回 `Option<u64>`：`None` 明确表达“停止重试”，调用方绝不会把 `0ms` 误判成“不再重试”。
