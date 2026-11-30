# 第 24 课真实项目源码精读指南

## 检索目标（用于关联的本地 Rust 仓库）

在关联仓库中观察成熟工程如何落实内存布局控制、零拷贝与发布性能调优：
1. 根目录 `Cargo.toml` 中的 `[profile.release]` 配置（`lto`、`codegen-units`、`panic`、`strip`）。
2. 热路径函数对 `Cow<'_, str>`、`with_capacity`、`buf.clear()` 复用以及 `Box<LargeType>` 大变体瘦身的运用。
3. `benches/` 目录下的基准测试代码（`criterion` 或 `std::hint::black_box`）。

## 推荐 `rg` 检索模式

```bash
rg -n "\[profile\.release\]" --glob "Cargo.toml"
rg -n "Cow<" --type rust
rg -n "with_capacity|black_box" --type rust
rg -n "size_of::<" --type rust
```

## 黑盒降噪提示

- 看到项目里用 `const _: () = assert!(std::mem::size_of::<MyStruct>() <= 64);` 这类静态断言时，留意它的工程意义：**在编译期锁死核心热路径类型的内存大小**，防止未来某次 PR 无意塞入大字段导致缓存行（64 字节）膨胀和性能回退！

## 兜底赏析片段（未关联仓库或无匹配时使用）

**来源：工业级 Rust 性能护栏 — 编译期大小静态断言 + `Cow<str>` 零拷贝路径**

```rust
use std::borrow::Cow;

#[derive(Debug)]
pub struct QueryError {
    pub code: u16,
    pub message: Cow<'static, str>,
}

/// 静态断言：把核心类型严格控制在单个 CPU 缓存行（64 字节）以内，防止未来回归膨胀！
const _: () = assert!(std::mem::size_of::<QueryError>() <= 32);

impl QueryError {
    /// 静态固定错误消息：零堆分配（Cow::Borrowed）
    pub const fn static_err(code: u16, msg: &'static str) -> Self {
        Self {
            code,
            message: Cow::Borrowed(msg),
        }
    }

    /// 动态拼装上下文消息：仅在需要时分配 String（Cow::Owned）
    pub fn dynamic_err(code: u16, msg: String) -> Self {
        Self {
            code,
            message: Cow::Owned(msg),
        }
    }
}
```

**解读要点**：
- `Cow<'static, str>` 是 Rust 生态极高频的地道设计：静态常量错误走 `Cow::Borrowed`（零分配、甚至可 `const fn`），需要携带动态参数时无缝切换到 `Cow::Owned`，调用方统一通过 `&*err.message` 透明读取。
- `const _: () = assert!(size_of::<T>() <= 32);` 是一行零成本的性能回归防线，广泛应用于 `rustc`、`tokio`、`polars`、`sled` 等高性能 Rust 项目中。
