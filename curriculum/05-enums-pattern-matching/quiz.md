# 第 05 课概念微测验（供 Skill 交互提问使用，严禁提前展示参考解析）

## 题 1：模式匹配中的意外所有权转移

下面代码能否编译通过？如果不能，该如何最小修改修复？

```rust
fn main() {
    let opt = Some(String::from("rust"));
    match opt {
        Some(s) => println!("got: {s}"),
        None => println!("empty"),
    }
    println!("after match: {opt:?}");
}
```

> 参考解析：
> **不能编译（E0382）**。`match opt` 中 `Some(s)` 按值解构，把 `opt` 里的 `String` 移动到了 `s` 中（发生部分移动），后续 `println!("{opt:?}")` 使用被部分移动的 `opt` 会报错。
> 最小修复：改成 `match &opt { Some(s) => ..., None => ... }`（利用 match ergonomics 自动借用），或 `match opt.as_deref()`。

---

## 题 2：`unwrap_or` 与 `unwrap_or_else` 的性能差异

下面两行代码在 `cached` 为 `Some(42)` 时，性能表现有什么本质不同？

```rust
let a = cached.unwrap_or(compute_expensive_default());
let b = cached.unwrap_or_else(|| compute_expensive_default());
```

> 参考解析：
> - 第一行 `unwrap_or(...)` 是**严格求值（Eager）**：即使 `cached` 已经是 `Some(42)`，`compute_expensive_default()` 依然会被先调用执行一次，然后结果被白白丢弃！
> - 第二行 `unwrap_or_else(...)` 是**惰性求值（Lazy）**：只有在 `cached` 为 `None` 时才会调用闭包。
> **工程经验**：默认值是常量/字面量（如 `0`、`""`）用 `unwrap_or`；默认值需要分配内存（如 `String::from(...)`、`Vec::new()`）或函数计算时，一律用 `unwrap_or_else`（或 `unwrap_or_default`）。

---

## 题 3：为什么 `enum` 中递归引用自身必须加 `Box`？

如果把第 05 课练习中的 `Expr::Add(Box<Expr>, Box<Expr>)` 写成 `Expr::Add(Expr, Expr)`，编译器会报 `E0072: recursive type has infinite size`。为什么？

> 参考解析：
> Rust 需要在编译期确定每个类型在栈上占用的精确字节数。`enum` 的大小取决于最大变体加判别标签（tag）；如果 `Expr` 直接内嵌两个 `Expr`，大小就是无限递归。用 `Box<Expr>` 把子表达式放到堆上后，栈上只存一个固定大小的指针（64 位平台上 8 字节），大小即可在编译期确定。
