# 第 05 课：枚举、模式匹配与代数数据类型（Enums & Pattern Matching）

> 预计学习时长：45 分钟 ｜ Rust 2024 Edition ｜ 依赖：纯标准库

## 学习目标

1. 理解 Rust 的 `enum` 并非 C/Java 式的整数常量集合，而是**带载荷的标签联合体（Tagged Union / Sum Type）**。
2. 学会用 `enum` 建模业务状态，践行 **“让非法状态在类型系统中无法表示（Make Illegal States Unrepresentable）”**。
3. 掌握 `match` 穷尽性检查、解构、守卫（Match Guard）、`@` 绑定，以及现代 Rust 高频语法 `if let`、`while let`、`let ... else` 和 `matches!`。
4. 熟练使用 `Option<T>` 彻底替代 `null`，掌握常用组合子（`map` / `and_then` / `unwrap_or` / `unwrap_or_else` / `as_ref`）。

---

## 跨语言心智模型对照

| 概念 | C++ / Java / Go | TypeScript | Rust (2024) |
| :--- | :--- | :--- | :--- |
| 枚举能力 | 基本是命名整数（C++ 需 `std::variant`） | Discriminated Union（需手写 `kind` 字段） | **原生带数据 `enum`**，内存紧凑且零额外包装 |
| 空值表示 | `nullptr` / `null` / `nil`（处处防 NPE） | `T \| null \| undefined` | **无 `null`**，统一用 `Option<T>`，编译期强迫处理 `None` |
| 分支匹配 | `switch`（易漏 case 或 fallthrough） | `switch`（穷尽检查需技巧） | **`match` 编译期强制穷尽检查**，新增变体时编译器指出所有漏改处 |

---

## 核心概念精讲

### 1. 用 `enum` 消灭非法状态

假设一个任务状态，在 Go/Java 里常写成一堆容易冲突的字段：`status: String`, `errorMsg: String`, `progress: int`。在 Rust 里，直接用 `enum` 精确建模：

```rust
enum JobState {
    Queued,
    Running { progress_pct: u8 },
    Succeeded { output_bytes: usize },
    Failed { code: u16, reason: String },
}
```
处于 `Queued` 时根本不可能存在 `reason` 或 `progress_pct`——**非法状态连构造都构造不出来**。

### 2. `Option<T>` 与空指针优化（Niche Optimization）

```rust
enum Option<T> {
    Some(T),
    None,
}
```
很多人担心把引用包一层 `Option<&T>` 会浪费内存？不会！因为 Rust 知道 `&T`、`Box<T>`、`String` 内部指针永不为 0，编译器会把全 0 位模式用来表示 `None`，因此 **`size_of::<Option<&T>>() == size_of::<&T>()`**（零额外内存开销！）。

**常用 `Option` 组合子**（比层层嵌套 `match` 简洁得多）：
- `opt.unwrap_or(default)` / `opt.unwrap_or_else(|| expensive())`（懒求值！）
- `opt.map(|x| x * 2)`（只转换内部值）
- `opt.and_then(|x| parse(x))`（扁平化链式 `Option`）
- `opt.as_ref()`（将 `&Option<String>` 转为 `Option<&String>`，避免匹配时意外移走所有权！）

### 3. `match` 进阶与 `let ... else`

- **解构 + 守卫 + `@` 绑定**：
  ```rust
  match code {
      200..=299 => "ok",
      c @ 400..=499 if c == 404 => "not found",
      400..=499 => "client error",
      500..=599 => "server error",
      _ => "unknown",
  }
  ```
- **`let ... else`（早返回神器）**：大幅减少 `if let` 缩进嵌套，特别适合函数开头参数/状态解包：
  ```rust
  let Some(user) = find_user(id) else {
      return Err("user not found");
  };
  // 此处 user 已经解包，直接处于外层作用域！
  ```
- **`matches!(val, Pattern)`**：需要判断“值是否匹配某模式”并返回 `bool` 时的首选宏。

---

## 常见坑点速查

1. **匹配 `&Option<String>` 或移动所有权**：如果对 `opt: Option<String>` 写 `if let Some(s) = opt { ... }`，`opt` 中的 `String` 会被移入 `s`。如果只想借用，写 `if let Some(s) = &opt`（或 `opt.as_deref()` 得到 `Option<&str>`）。
2. **滥用 `_ => ...` 通配符**：虽然能通过编译，但当你以后给 `enum` 新增一个变体时，`_` 会静默吞掉新变体，让你失去编译器帮你全局定位漏改处的最大红利！尽量显式列出所有变体。
3. **滥用 `.unwrap()`**：生产代码里 `.unwrap()` 相当于埋雷，只有在测试或你能证明不变量成立时（此时优先用 `.expect("原因")`）才使用。

---

## 动手体验示例

```bash
cargo run --manifest-path curriculum/05-enums-pattern-matching/examples/Cargo.toml
```

体验带数据 `enum`、穷尽 `match`、`let ... else`、`Option` 零开销尺寸验证与 `as_deref()` 借用技巧。

## 延伸参考

- [The Rust Programming Language - Ch.6 Enums and Pattern Matching](https://doc.rust-lang.org/stable/book/ch06-00-enums.html)
- [Rust 语言圣经 - 模式匹配](https://course.rs/basic/match-pattern/intro.html)
