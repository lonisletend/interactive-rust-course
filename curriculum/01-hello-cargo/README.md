# 第 01 课：工具链、Cargo 与表达式思维

> 预计学习时长：40 分钟 ｜ Rust 2024 Edition ｜ 依赖：纯标准库

## 学习目标

1. 熟悉 Cargo 核心工作流（`check` / `test` / `clippy` / `fmt`）及 Rust 2024 Edition 的默认约定。
2. 建立 **“默认不可变（Immutable by Default）”** 与 **变量遮蔽（Shadowing）** 的直觉。
3. 掌握 Rust 的 **面向表达式（Expression-Oriented）** 风格，理解分号 `;` 对返回值的语义影响。
4. 熟练使用 `if`、`loop`、`while`、`for` 作为表达式或带标签控制流。

---

## 跨语言心智模型对照

| 概念 | C++ / Java / Go | Python / JS | Rust (2024) |
| :--- | :--- | :--- | :--- |
| 变量可变性 | 默认可变（`const`/`final` 才不可变） | 默认可变（JS `const` 仅禁重绑） | **默认不可变**，必须显式 `let mut` |
| 同名变量重声明 | 同作用域报错 | 覆盖原变量值 | **遮蔽（Shadowing）**：`let x = ...` 可改变类型与可变性 |
| `if` / 代码块 | 语句（需三元运算符 `?:`） | Python 有 `a if c else b` | **本身就是表达式**，无 `?:` 运算符 |
| 空返回类型 | `void` / 无返回值 | `None` / `undefined` | 单元类型 `()`（零大小类型 ZST） |
| 整数溢出 | C++ 有符号 UB；Java/Go 回绕 | Python 任意精度 | Debug 模式 panic，Release 模式二补码回绕（需明确则用 `checked_*`/`saturating_*`/`wrapping_*`） |

---

## 核心概念精讲

### 1. Cargo 高频命令（日常肌肉记忆）

- `cargo check`：只做类型与借用检查，**不生成二进制**，日常写代码反馈最快。
- `cargo test`：运行单元测试、集成测试和文档测试。
- `cargo clippy --all-targets`：官方静态分析器，帮你把“像 C++/Go 的 Rust”改成地道 Rust。
- `cargo fmt`：统一官方代码风格，告别团队格式争论。

### 2. 默认不可变、常量与遮蔽（Shadowing）

```rust
let count = 10;          // 不可变绑定
let mut total = 0;       // 显式可变
total += count;

const MAX_RETRIES: u32 = 3; // 编译期常量，必须显式标注类型

// Shadowing：允许复用变量名甚至改变类型，原值不受破坏
let raw = "  42  ";
let raw = raw.trim();
let raw: i32 = raw.parse().unwrap();
```

**为什么推荐优先用不可变 + Shadowing？**
数据转换流水线中，每一步转换完后可以重新绑定为不可变变量，避免后续代码意外修改中间态，这比开一个 `mut` 变量到处改安全得多。

### 3. 一切皆表达式（Expression vs Statement）

在 Rust 中，**加分号变成语句（求值为 `()`），不加分号则是块/函数的返回值**：

```rust
fn classify(score: i32) -> &'static str {
    if score >= 90 {
        "A"
    } else if score >= 60 {
        "Pass"
    } else {
        "Fail"
    }
}
```

- `if` 的每个分支必须返回**相同类型**。
- `{ ... }` 代码块也是表达式，适合限制临时变量作用域。
- `loop` 可以通过 `break value;` 直接返回值，还支持 `'outer: loop` 标签精准跳出多层嵌套循环。

### 4. 数值类型与显式转换

Rust **拒绝隐式数值类型转换**（不会像 C/C++ 那样悄悄把 `i32` 变成 `i64` 或截断）：
- 整数：`i8/i16/i32/i64/i128/isize` 与 `u8..usize`（索引必须用 `usize`）。
- 显式转换用 `as`（截断/强转，需谨慎）或更安全的 `i64::from(x)` / `u32::try_from(x)`。
- 生产代码中涉及金钱、配额、计数时，优先使用 `checked_add`、`saturating_sub` 等显式溢出语义方法。

---

## 常见坑点速查

1. **多写一个分号导致返回 `()`**：函数声明 `-> i32`，最后一行写了 `x + 1;` → 报 `E0308: mismatched types, expected i32, found ()`。
2. **`mut` 不能改类型，Shadowing 可以**：`let mut s = "123"; s = s.len();` 会报错；`let s = s.len();` 合法。
3. **数组/切片下标必须是 `usize`**：`let i: i32 = 0; arr[i]` 编译失败，需用 `usize`。

---

## 动手体验示例

运行本课示例程序，观察表达式、遮蔽、带值 `loop` 与显式溢出运算的效果：

```bash
cargo run --manifest-path curriculum/01-hello-cargo/examples/Cargo.toml
```

> 建议打开 `curriculum/01-hello-cargo/examples/src/main.rs`，试着取消注释其中的 `[反例]` 代码，亲眼看一次 `rustc` 的报错提示。

## 延伸参考

- [The Rust Programming Language - Ch.3 Common Programming Concepts](https://doc.rust-lang.org/stable/book/ch03-00-common-programming-concepts.html)
- [Rust 语言圣经 - 变量绑定与解构 / 流程控制](https://course.rs/basic/variable.html)
