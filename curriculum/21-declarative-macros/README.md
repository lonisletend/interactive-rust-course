# 第 21 课：声明宏（`macro_rules!`）与卫生性（Declarative Macros & Hygiene）

> 预计学习时长：45 分钟 ｜ Rust 2024 Edition ｜ 依赖：纯标准库

## 学习目标

1. 理解 Rust 声明宏与 C/C++ 预处理器 `#define` 的本质差异：**基于语法树 Token 匹配，而非纯文本替换**。
2. 熟练掌握常用元变量指示符（`expr`、`ident`、`ty`、`tt`、`vis`、`path`、`pat`）与重复语法（`$(...)*`、`$(...)+`、`$(...)?` 及可选尾随逗号 `$(,)?`）。
3. 理解**宏卫生性（Hygiene）**机制：宏内部局部变量为何不会污染调用方作用域，以及何时需要显式传入 `$var:ident`。
4. 掌握 `#[macro_export]` 与 `$crate` 路径解析规则，能够编写样板消除宏与 **TT Muncher** 递归小 DSL。

---

## 跨语言心智模型对照

| 概念 | C / C++ | Go / Java / Python | Rust (2024) |
| :--- | :--- | :--- | :--- |
| 宏工作层级 | 预处理器纯文本替换（易受运算符优先级与变量名冲突坑害） | 无原生语法宏（Go 用 `go generate`，Java 用注解处理器，Python 靠运行期反射） | **编译期 Token Tree 模式匹配**，保留语法优先级且受编译器类型检查 |
| 变长参数 | `...` / `va_list`（弱类型）或 C++ 变参模板 | `...T` / `*args`（运行期切片或元组） | `$(...)*` / `$(...)+` **编译期展开**，零运行期开销 |
| 名称冲突防护 | 无卫生性（常靠 `__LINE__` 或长前缀硬躲） | 不适用 | **默认卫生（Hygienic）**：宏内 `let x` 与调用方 `let x` 互不干扰 |
| 跨模块/跨包调用 | `#include` 头文件全局暴露 | N/A | `#[macro_export]` 导出到 crate 根，内部用 `$crate::...` 避免路径丢失 |

---

## 核心概念精讲

### 1. `macro_rules!` 的核心结构与元变量指示符

声明宏像编译期的 `match`：从上到下按分支匹配输入的 Token 序列，命中第一条后按模板展开。

常用元变量指示符（Fragment Specifiers）：

| 指示符 | 匹配内容 | 示例 | 合法后继 Token（Follow-set） |
| :--- | :--- | :--- | :--- |
| `expr` | 任意表达式 | `1 + 2`、`foo(x)`、`\|x\| x * 2` | 仅限 `=>` `,` `;` |
| `ident` | 标识符或关键字 | `UserId`、`count` | 任意 |
| `ty` | 类型 | `u64`、`Vec<String>` | `{` `[` `,` `=>` `:` `=` `>` `;` `as` `where` |
| `vis` | 可见性修饰符（可空） | `pub`、`pub(crate)` 或空 | `,` `ident` `priv` 等 |
| `path` | 类型/模块路径 | `std::fmt::Display` | 同 `ty` |
| `pat` | 模式 | `Some(x)`、`1..=10` | `=>` `,` `=` `if` `in` |
| `tt` | 单个 Token Tree（含整对括号 `(...)`/`[...]`/`{...}`） | 几乎万物 | 任意（最灵活！） |

> **关键细节**：`expr` 后面只能跟 `=>`、`,` 或 `;`，否则编译报错（防止语法歧义）。设计 DSL 分隔符时优先选择 `=>`、`,`、`;`。

### 2. 重复匹配与尾随逗号

```rust
macro_rules! hash_map {
    // 匹配 0 个或多个 `k => v`，用逗号分隔，末尾允许可选逗号 $(,)?
    ( $( $k:expr => $v:expr ),* $(,)? ) => {{
        let mut map = ::std::collections::HashMap::new();
        $(
            map.insert($k, $v);
        )*
        map
    }};
}
```

- `$( ... )*`：匹配 0 次或多次；
- `$( ... )+`：匹配 1 次或多次；
- `$( ... )?`：匹配 0 次或 1 次（最常用于 `$(,)?` 兼容尾随逗号）；
- 外层双花括号 `{{ ... }}`：内层 `{ ... }` 构成一个独立表达式块，使宏调用可以直接出现在 `let m = hash_map! { ... };` 右侧。

### 3. 宏卫生性（Hygiene）

在 C 语言中写 `#define SWAP(a, b) { int tmp = a; a = b; b = tmp; }`，如果调用方恰好有个变量叫 `tmp`，就会酿成灾难。

在 Rust 中，声明宏对**局部变量绑定是卫生的（Hygienic）**：
- 宏内部定义的 `let tmp = ...;` 属于宏自身的语法上下文，**绝不会覆盖或冲突**调用方的 `let tmp = ...;`；
- 反过来，宏内部也**不能凭空直接引用**调用方作用域里未传入的局部变量（除非把变量名作为 `$x:ident` 显式传进来）。

> 注意：Rust 声明宏的卫生性主要针对**局部变量**；对于结构体名、函数名、模块路径等项（Items），仍需通过 `$crate::...` 或显式命名加以控制。

### 4. `#[macro_export]`、`$crate` 与 TT Muncher

- **跨 crate 路径安全**：一旦给宏加上 `#[macro_export]`，其他 crate 调用你的宏时，可能根本没有 `use std::collections::HashMap;` 或 `use your_crate::Helper;`。因此在导出宏展开体中：
  - 引用标准库类型优先用绝对路径 `::std::...` 或 `::core::...`；
  - 引用本 crate 内部项或递归调用自身，务必使用 `$crate::...`（例如 `$crate::pipe!(...)`）。
- **TT Muncher（Token Tree 吞吐器）**：当规则需要逐步消费任意长度的序列时，用递归模式每次剥离头部 1~2 个元素，把剩余部分 `$($rest:tt)*` 递归交给自身（或 `@internal` 内部规则）处理。

```rust
#[macro_export]
macro_rules! count_tts {
    () => { 0usize };
    ($head:tt $($tail:tt)*) => { 1usize + $crate::count_tts!($($tail)*) };
}
```
> **小技巧**：更高效且无递归深度限制的计数写法是 `<[()]>::len(&[ $( $crate::replace_expr!($x ()) ),* ])`，可直接在 `const` 上下文求值且不怕上千个参数爆掉 `recursion_limit`！

---

## 常见坑点速查

1. **忘记处理尾随逗号**：写了 `$( $x:expr ),*` 却没加 `$(,)?`，用户多行格式化时末尾多一个逗号就编译失败。养成习惯加上 `$(,)?`。
2. **展开体漏写外层块 `{ ... }`**：包含多条语句的宏展开体若不用 `{{ ... }}` 包成单个表达式块，在 `let x = my_macro!(...);` 中会报语法错误。
3. **跨 crate 调用找不到类型**：宏里写了 `HashMap::new()` 而没写 `::std::collections::HashMap::new()`，在本文件测试全绿，换到集成测试或外部 crate 立刻报 `cannot find type HashMap`。
4. **过度使用声明宏**：能用普通函数、泛型或 trait 解决的问题，**永远优先写函数/泛型**。宏会降低 IDE 补全与报错可读性，仅在需要消除结构性样板代码、变参或轻量化 DSL 时使用。

---

## 动手体验示例

```bash
cargo run --manifest-path curriculum/21-declarative-macros/examples/Cargo.toml
```

体验 `hash_map!`、Newtype 样板消除宏、宏卫生性验证与 TT Muncher 管道宏。

## 延伸参考

- [The Rust Reference - Macros By Example](https://doc.rust-lang.org/reference/macros-by-example.html)
- [The Little Book of Rust Macros](https://veykril.github.io/tlborm/)
- [The Rust Programming Language - Ch.20 Macros](https://doc.rust-lang.org/stable/book/ch20-05-macros.html)
