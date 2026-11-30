# 第 04 课真实项目源码精读指南

## 检索目标（用于关联的本地 Rust 仓库）

在关联仓库中重点查找：
1. **Builder 模式**：`struct ...Builder` 与 `pub fn build(self)`。
2. **Newtype 强类型包装**：单字段元组结构体 `pub struct XxxId(pub ...)` 或 `struct Wrapper(...)`。
3. **消费式状态转换方法**：接收 `self`（而非 `&self`）的方法，体会如何用类型系统防止误用。

## 推荐 `rg` 检索模式

```bash
rg -n "struct .*Builder" --type rust
rg -n "pub fn build\(" --type rust
rg -n "pub struct [A-Za-z0-9_]+\([^)]+\);" --type rust
```

## 黑盒降噪提示

- 如果 Builder 上带有 `#[derive(...)]`、泛型 `<T>` 或返回 `Result<T, Error>`，请告知学习者把宏/泛型/错误类型当作暂时的黑盒，聚焦结构体字段私有化、方法接收者（`&self`/`&mut self`/`self`）和链式构造设计。

## 兜底赏析片段（未关联仓库或无匹配时使用）

**来源：标准库 `std::fs::OpenOptions` 风格的 Builder 设计**

```rust
use std::fs::OpenOptions;

// 标准库用 Builder 替代了 C 语言难以记忆的 fopen("a+b") 字符串标志位
let _opts = OpenOptions::new()
    .read(true)
    .write(true)
    .create(true)
    .append(true);
```

**解读要点**：
- 注意 `OpenOptions` 的链式方法返回的是 `&mut Self`（借用式 Builder），而 `PoolConfigBuilder` 返回的是 `Self`（消费式 Builder）。
- **选型对比**：如果 Builder 需要被复用或根据 `if` 条件动态追加选项，`&mut Self` 更顺手；如果是一次性链式构造且想把内部的 `String`/`Vec` 零拷贝移入最终对象，`self -> Self` 更干净高效。
