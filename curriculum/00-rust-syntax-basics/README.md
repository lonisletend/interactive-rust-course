# 第 00 课：Rust 基础语法速通（Rust Syntax Basics）

> 预计学习时长：40 分钟 ｜ Rust 2024 Edition ｜ 依赖：纯标准库
>
> **适合人群**：已有其他语言（C++ / Go / Java / Python / TypeScript）经验，但第一次写 Rust 语法的开发者。如果你已熟悉 Rust 基础语法，可在初始化时通过 `--start-lesson 01` 直接从第 01 课开始。

## 学习目标

1. 掌握 Rust 程序基本结构、注释风格，以及高频内置宏（`println!` / `eprintln!` / `format!` / `dbg!` / `assert_eq!`）。
2. 全面熟悉标量类型（整数、浮点、`bool`、`char`）与基础复合类型（元组 `Tuple`、定长数组 `Array`）及解构写法。
3. 掌握函数签名、显式参数/返回类型、尾表达式返回与发散类型 `!`。
4. 熟练书写 `if`/`while`/`for`/`loop` 控制流与区间表达式（`0..5` vs `0..=5`）。
5. 理解 `mod`、`pub`、`use` 与模块路径（`crate::` / `super::` / `self::`）的基础规则。

---

## 跨语言基础语法对照表

| 语法元素 | C++ / Java / Go | Python / TypeScript | Rust (2024) |
| :--- | :--- | :--- | :--- |
| 变量声明 | `int x = 1;` / `x := 1` | `x = 1` / `const x = 1` | `let x: i32 = 1;`（默认不可变，`let mut` 可变） |
| 函数定义 | `int add(int a, int b)` / `func add(a, b int) int` | `def add(a: int, b: int) -> int:` | `fn add(a: i32, b: i32) -> i32 { a + b }` |
| 字符 vs 字符串 | C/Java `'a'` 是 1~2 字节；Go `rune` 是 4 字节 | 无独立 char | **`char` 是 4 字节 Unicode 标量值**（单引号 `'中'`），字符串用双引号 `"abc"` |
| `if` 条件 | C/Java 需括号；Go 无括号且必须 `bool` | Python 无括号有隐式真值 | **无括号，且条件必须是严格 `bool`**（写 `if 1` 直接报错） |
| 区间循环 | `for (int i=0; i<5; i++)` | `for i in range(5):` | `for i in 0..5`（不含 5）或 `for i in 0..=5`（含 5） |
| 格式化打印 | `printf` / `fmt.Printf` | `f"{x}"` / `` `${x}` `` | `println!("{x}")`、`println!("{x:?}")`（Debug 打印） |
| 可见性默认 | Java package / C++ private / Go 小写私有 | 默认公开 | **默认模块内私有**，加 `pub` 才对外公开 |

---

## 核心语法精讲

### 1. 注释与常用内置宏（带 `!` 的就是宏）

```rust
// 单行注释
/* 块注释 */

/// 文档注释（支持 Markdown，可用 `cargo doc` 生成文档，里面的代码块还会被 `cargo test` 执行！）
pub fn greet(name: &str) -> String {
    format!("Hello, {name}!") // 拼接并返回 String，不打印
}

fn demo_macros() {
    let x = 42;
    let pair = (1, "rust");
    println!("Display 打印: x = {x}");          // 实现 Display 的类型用 {}
    println!("Debug 打印: pair = {pair:?}");    // 元组/数组/结构体用 {:?}
    println!("美化 Debug: {pair:#?}");          // 多行缩进版 Debug
    eprintln!("错误/诊断信息输出到 stderr");
    let doubled = dbg!(x * 2);                  // 打印文件名、行号、表达式与值，并把值原样返回！
    assert_eq!(doubled, 84);
}
```

### 2. 标量类型（Scalar Types）

- **整数**：有符号 `i8 / i16 / i32 / i64 / i128 / isize`；无符号 `u8 / u16 / u32 / u64 / u128 / usize`。
  - 默认推断为 `i32`；数组/切片下标与长度统一用 `usize`。
  - 支持下划线分隔和类型后缀：`1_000_000u64`、`0xff`（十六进制）、`0b1010_0101`（二进制）、`b'A'`（`u8` 字节字面量）。
- **浮点**：`f32`、`f64`（默认 `f64`，符合 IEEE-754）。
- **布尔**：`bool`（`true` / `false`，占 1 字节）。
- **字符**：`char`（占 **4 字节**，表示一个 Unicode 标量值，例如 `'a'`、`'中'`、`'🦀'`；注意单引号是 `char`，双引号是 `&str`）。

### 3. 基础复合类型：元组（Tuple）与定长数组（Array）

```rust
// 1. 元组：长度固定，各元素类型可以不同
let record: (u32, f64, bool) = (1001, 98.5, true);
let (id, score, passed) = record; // 模式解构
let first = record.0;             // 用 .0 / .1 / .2 按索引访问
let unit: () = ();                // 空元组即单元类型（相当于 void）

// 2. 定长数组：长度是类型的一部分，分配在栈上
let primes: [i32; 5] = [2, 3, 5, 7, 11];
let zeros = [0u8; 16];            // [初始值; 长度]，快速初始化 16 个 0
let len = primes.len();           // 5
// 下标越界在 Rust 中不是未定义行为，而是运行时安全 panic（编译期已知常量越界则直接编译报错）
```

### 4. 函数定义、返回值与 `!` 发散类型

- **参数必须显式写类型**，编译器绝不做函数签名推断（保持接口契约清晰）。
- **最后一行不加分号的表达式**即为返回值；中途提前返回才写 `return expr;`。
- 没有返回值的函数实际返回单元类型 `()`（可省略 `-> ()`）。
- 永不返回的表达式/函数返回**发散类型 `!`**（Never Type），例如 `panic!()`、`todo!()`、`break`、`return`——因此可以放进任意类型的分支里通过编译。

```rust
fn clamp_min(val: i32, min_val: i32) -> i32 {
    if val < min_val {
        return min_val; // 提前返回
    }
    val // 尾表达式返回（无分号）
}
```

### 5. 控制流与区间（Range）

```rust
// if：条件无括号，必须是 bool；可以作为表达式赋值
let sign = if x > 0 { 1 } else if x < 0 { -1 } else { 0 };

// while：条件循环
let mut n = 3;
while n > 0 {
    n -= 1;
}

// for + Range：最常用的安全遍历方式（无 C 风格 `for(i=0; i<n; i++)`）
for i in 0..5 {}         // 0, 1, 2, 3, 4（左闭右开）
for i in 0..=5 {}        // 0, 1, 2, 3, 4, 5（双闭区间）
for i in (1..=3).rev() {} // 倒序：3, 2, 1

// 遍历数组并拿下标
let arr = [10, 20, 30];
for (idx, val) in arr.iter().enumerate() {
    println!("{idx}: {val}");
}
```

### 6. 模块、可见性与导入（`mod` / `pub` / `use`）

Rust 用 `mod` 组织命名空间，**默认一切都是模块私有的**（子模块可以访问父模块的私有项，但父模块/外部不能访问子模块的私有项，除非标记 `pub`）：

```rust
pub mod geometry {
    pub fn area(w: u32, h: u32) -> u32 {
        helper_mul(w, h)
    }

    fn helper_mul(a: u32, b: u32) -> u32 { // 私有辅助函数
        a * b
    }
}

use crate::geometry::area; // 导入到当前作用域；也可用 super::（父模块）或 self::（当前模块）
```

---

## 常见坑点速查

1. **写 `if count { ... }` 报 `E0308`**：Rust 没有隐式真值转换，必须显式写 `if count != 0`。
2. **混淆 `'a'` 与 `"a"`**：`'a'` 是 `char`，`"a"` 是 `&str`；`println!('a')` 会报错，第一个参数必须是字符串字面量格式串（如 `println!("{}", 'a')`）。
3. **数组与向量混淆**：`[i32; 5]` 长度固定在栈上（第 00 课）；动态增长的数组是 `Vec<i32>`（第 07 课深潜）。
4. **忘记 `pub` 导致测试/外部无法调用**：在 `lib.rs` 中定义的函数、子模块及模块内函数，要让外部或集成测试 `tests/` 访问，整条路径都需要 `pub`。

---

## 动手体验示例

```bash
cargo run --manifest-path curriculum/00-rust-syntax-basics/examples/Cargo.toml
```

打开 `curriculum/00-rust-syntax-basics/examples/src/main.rs`，可取消注释 `[反例]` 亲眼体验 Rust 编译器清晰的错误提示。

## 延伸参考

- [The Rust Programming Language - Ch.3 Data Types / Functions / Control Flow](https://doc.rust-lang.org/stable/book/ch03-02-data-types.html)
- [The Rust Programming Language - Ch.7 Managing Growing Projects (Packages, Crates, Modules)](https://doc.rust-lang.org/stable/book/ch07-00-managing-growing-projects-with-packages-crates-and-modules.html)
- [Rust by Example - Primitives & Modules](https://doc.rust-lang.org/rust-by-example/primitives.html)
