# 第 10 课：生命周期深入理解（Lifetimes Deep Dive）

> 预计学习时长：55 分钟 ｜ Rust 2024 Edition ｜ 依赖：纯标准库

## 学习目标

1. 破除误解：理解生命周期标注**绝不会改变或延长值的存活时间**，而是向编译器说明“输入引用与输出引用之间的存活约束关系”。
2. 掌握函数签名中的显式生命周期（含多独立生命周期 `'a, 'b`）、结构体持有引用（`struct Excerpt<'a>`）以及**三条生命周期省略规则**。
3. 彻底分清 `&'static T` 与 `T: 'static` 的本质差异，不再被线程/泛型中的 `'static` 报错吓住。
4. 掌握高阶 Trait Bound **`for<'a>`（HRTB）** 与 **Rust 2024 新特性：`impl Trait` 生命周期默认捕获规则及 `+ use<..>` 精确捕获（Precise Capturing）**。

---

## 跨语言心智模型对照

| 概念 | C++ | Go / Java / Python | Rust (2024) |
| :--- | :--- | :--- | :--- |
| 引用/视图有效性 | `std::string_view` / 指针极易悬垂，全靠人工约束 | GC 自动将逃逸对象分配到堆上，无悬垂但有 GC 停顿 | **编译期生命周期检查**，零开销视图（`&'a str`）且保证绝不悬垂 |
| 静态/长寿命数据 | 静态存储期 `static` / 全局常量 | 堆对象由 GC 兜底 | `&'static T`（程序全程有效引用）与 `T: 'static`（不含短命引用的所有权类型） |
| 泛型回调接收临时借用 | 模板函数参数自动推导引用 | 函数值直接传参（GC 托管） | **HRTB `for<'a> Fn(&'a str) -> &'a str`**（保证回调能处理任意短命局部借用） |

---

## 核心概念精讲

### 1. 显式生命周期与“避免过度约束”

当函数返回一个引用时，编译器必须知道该引用到底借自哪个参数，从而确保在调用方使用返回值期间，对应的源数据不会提前销毁：

```rust
// 返回值可能来自 x 也可能来自 y，因此输出生命周期受限于两者的交集（较短者）
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() >= y.len() { x } else { y }
}

// 关键：如果返回值只来自 first，千万不要把 second 也标成 'a！
fn first_if_contains<'a, 'b>(first: &'a str, needle: &'b str) -> Option<&'a str> {
    first.contains(needle).then_some(first)
}
```

结构体只要包含引用字段，就必须声明生命周期参数，意思是“**结构体实例本身绝不能活得比它所引用的数据更久**”：

```rust
struct Header<'a> {
    name: &'a str,
    value: &'a str,
}
```

### 2. 三条生命周期省略规则（Lifetime Elision）

日常写 `fn first_word(s: &str) -> &str` 时不必写 `'a`，是因为编译器按固定顺序应用三条规则：
1. **输入规则**：每个被省略生命周期的输入引用参数，各自获得一个**独立**的生命周期参数（`fn f(x: &str, y: &str)` 展开为 `fn f<'a, 'b>(x: &'a str, y: &'b str)`）。
2. **单输入规则**：如果输入位置**恰好只有一个**生命周期参数，则把它赋给所有被省略的输出生命周期。
3. **方法接收者规则**：如果存在 `&self` 或 `&mut self`（方法），则把 `self` 的生命周期赋给所有被省略的输出生命周期。

若走完三条规则后，输出位置仍有未确定的生命周期（例如 `fn longest(x: &str, y: &str) -> &str`），编译器就会拒绝猜测并要求你显式标注。

### 3. `'static` 的两种含义（最常见误区！）

- **`&'static str`（引用生命周期）**：这个引用指向的数据活到整个程序结束（如编译进二进制只读段的字符串字面量，或 `Box::leak` 出来的内存）。
- **`T: 'static`（Trait Bound 约束）**：意思是“类型 `T` **不包含任何非 `'static` 的短命引用**”。
  - `String`、`Vec<i32>`、`i32` **全部满足 `T: 'static`**！因为它们拥有自己的数据，想活多久就活多久，不受任何外部栈帧约束。
  - `&'a str`（局部借用）**不满足** `T: 'static`。

### 4. 高阶 Trait Bound（HRTB：`for<'a>`）

假设你要写一个高阶函数：在函数**内部**创建一个临时局部 `String`，然后把 `&local` 传给外部传入的闭包 `f`。如果写 `fn apply<'a, F: Fn(&'a str) -> &'a str>(f: F)` 会编译失败——因为 `'a` 是调用方选定的外部生命周期，一定比函数内部局部变量活得长！

正确写法是使用 **HRTB**：`F: for<'a> Fn(&'a str) -> &'a str`（读作：“对于**任意**生命周期 `'a`，`F` 都能接受 `&'a str` 并返回 `&'a str`”）。（注：当参数直接写 `Fn(&str) -> &str` 时，编译器也会通过省略规则自动展开为 `for<'a> Fn(&'a str) -> &'a str`。）

### 5. Rust 2024 重点：RPIT 默认捕获与 `+ use<..>` 精确捕获

在 **Rust 2024 Edition** 中，返回位置 `impl Trait`（RPIT）发生了重大变化：**默认捕获作用域内所有泛型类型参数与生命周期参数**。

看一个典型场景：
```rust
// Rust 2024 中，如果不加 `+ use<'a>`，返回类型会默认同时捕获 `needle` 的匿名生命周期！
// 导致调用方在迭代期间无法 drop 或修改 `needle`！
pub fn lines_matching<'a>(
    text: &'a str,
    needle: &str,
) -> impl Iterator<Item = &'a str> + use<'a> {
    let owned_needle = needle.to_owned();
    text.lines().filter(move |line| line.contains(&owned_needle))
}
```
加上 **`+ use<'a>`**（精确捕获语法，Precise Capturing）后，我们明确向编译器与调用方承诺：“返回的迭代器只借用了 `'a`（`text`），与 `needle` 无关”，调用方哪怕立刻销毁 `needle` 也完全合法！

---

## 常见坑点速查

1. **盲目给所有参数标同一个 `'a`**：当函数有多个引用参数、但返回值只依赖其中某一个时，全部标 `'a` 会把无关参数的借用强行锁死到返回值消亡。
2. **误把“编译器提示加 `'static`”理解为“把变量改成 `static` 全局变量”**：遇到 `T: 'static` 报错时，99% 的正确修复是**传拥有所有权的 `String` / `Vec<T>`（而非 `&str` / `&[T]`）**。
3. **试图手写自引用结构体**：例如 `struct Doc<'a> { buf: String, slice: &'a str }` 让 `slice` 指向自己的 `buf`——在 Rust 中值移动会改变地址，常规安全代码无法构造自引用结构体，应改为存字节索引区间 `Range<usize>`。

---

## 动手体验示例

```bash
cargo run --manifest-path curriculum/10-lifetimes-deep-dive/examples/Cargo.toml
```

体验独立生命周期、持有引用的结构体、`T: 'static` 接受 `String`、HRTB `for<'a>` 以及 Rust 2024 `+ use<'a>` 精确捕获如何解放无关借用！

## 延伸参考

- [The Rust Programming Language - Ch.10.3 Validating References with Lifetimes](https://doc.rust-lang.org/stable/book/ch10-03-lifetime-syntax.html)
- [The Rust Edition Guide (2024) - RPIT Lifetime Capture Rules](https://doc.rust-lang.org/edition-guide/rust-2024/rpit-lifetime-capture.html)
- [Common Rust Lifetime Misconceptions](https://github.com/pretzelhammer/rust-blog/blob/master/posts/common-rust-lifetime-misconceptions.md)
