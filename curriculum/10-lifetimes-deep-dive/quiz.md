# 第 10 课概念微测验（供 Skill 交互提问使用，严禁提前展示参考解析）

## 题 1：三条生命周期省略规则实战推导

根据三条省略规则，下面哪几个函数签名**不需要**显式标注生命周期就能通过编译？

```rust
fn f1(s: &str) -> &str;
fn f2(a: &str, b: &str) -> &str;
impl Foo {
    fn f3(&self, other: &str) -> &str;
}
```

> 参考解析：
> - `f1` **通过**：规则 1 给 `s` 赋 `'a`，规则 2 发现只有一个输入生命周期，自动赋给返回值 -> `fn f1<'a>(s: &'a str) -> &'a str`。
> - `f2` **编译失败（E0106）**：规则 1 给 `a`、`b` 分别赋 `'a`、`'b`；有两个输入生命周期且没有 `&self`，规则 2、3 均不适用，返回值生命周期不确定。
> - `f3` **通过**：规则 3 适用，因为存在 `&self`，返回值自动借用自 `&self` 的生命周期。

---

## 题 2：`T: 'static` 经典误区

在多线程中，`std::thread::spawn` 要求闭包满足 `F: 'static`。下面代码里 `msg` 是在 `main` 中临时创建的局部 `String`，它能满足 `'static` 约束吗？为什么？

```rust
let msg = String::from("hello");
std::thread::spawn(move || {
    println!("{msg}");
});
```

> 参考解析：
> **完全满足，能通过编译！**
> `T: 'static` 的真实含义是“类型 `T` 内部不包含任何非 `'static` 的短命借用”，而不是“变量必须活到程序结束或必须是全局变量”。`msg` 是拥有所有权的 `String`，通过 `move` 移入闭包后，闭包不借用任何外部栈帧，因此满足 `'static`。相反，如果闭包捕获的是 `&msg`，则无法满足 `'static`。

---

## 题 3：过度约束（Over-constraining）生命周期的后果

下面函数把 `pattern` 也标注成了 `'a`。这会导致什么不必要的使用限制？

```rust
fn strip_if_present<'a>(text: &'a str, pattern: &'a str) -> &'a str {
    text.strip_prefix(pattern).unwrap_or(text)
}
```

> 参考解析：
> 即使函数体返回的切片**只可能来自 `text`**，签名却向编译器声明返回值也依赖于 `pattern` 的生命周期 `'a`。结果如果调用方把一个临时构造的 `String`（例如 `let pat = format!("{prefix}:");`）作为 `pattern` 传进去，只要返回值还在使用，`pat` 就不能被释放或修改！
> 修复方法：给 `pattern` 独立生命周期（`fn strip_if_present<'a>(text: &'a str, pattern: &str) -> &'a str`）。

---

## 题 4：Rust 2024 中 `+ use<..>` 精确捕获解决了什么问题？

在 Rust 2024 Edition 下，为什么下面函数如果不加 `+ use<'a>`，调用方在迭代器存续期间无法释放 `prefix`？

```rust
fn prefixed_lines<'a>(doc: &'a str, prefix: &str) -> impl Iterator<Item = &'a str> + use<'a> {
    let owned = prefix.to_owned();
    doc.lines().filter(move |l| l.starts_with(&owned))
}
```

> 参考解析：
> Rust 2024 改变了返回位置 `impl Trait`（RPIT）的默认生命周期捕获规则：不写 `use<..>` 时，返回的不透明类型默认**捕获所有在作用域内的生命周期参数**（包括 `prefix: &str` 的匿名生命周期）。因此哪怕函数体内其实把 `prefix` 复制成了 `owned: String`，编译器仍会保守地认为返回迭代器借用了 `prefix`。
> 显式加上 `+ use<'a>` 后，告诉编译器返回类型仅捕获 `'a`，调用方可以立刻销毁或可变借用 `prefix`。
