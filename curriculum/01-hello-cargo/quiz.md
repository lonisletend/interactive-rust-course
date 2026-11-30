# 第 01 课概念微测验（供 Skill 交互提问使用，严禁提前展示参考解析）

## 题 1：分号与块表达式返回值

下面代码能否编译？如果能，输出什么？如果不能，原因是什么？

```rust
fn double_or_zero(x: i32) -> i32 {
    let y = {
        let tmp = x * 2;
        tmp;
    };
    y
}
```

> 参考解析：
> **不能编译（E0308）**。代码块末尾的 `tmp;` 带了分号，使它从表达式变成了语句，因此整个块求值为单元类型 `()`，进而 `y` 的类型为 `()`，与函数声明的返回类型 `i32` 冲突。去掉 `tmp;` 的分号即可。

---

## 题 2：Shadowing 与 `mut` 的区别

下面两段代码，哪一段可以编译通过？为什么？

```rust
// 片段 A
let mut spaces = "   ";
spaces = spaces.len();

// 片段 B
let spaces = "   ";
let spaces = spaces.len();
```

> 参考解析：
> **片段 B 可以编译，片段 A 编译失败（E0308）**。
> `mut` 只允许修改同一类型变量的值，不能改变变量的静态类型（`&str` 不能变成 `usize`）。而片段 B 使用了 `let` 遮蔽（Shadowing），本质是创建了一个同名的新变量，允许改变类型。

---

## 题 3：无 `else` 的 `if` 表达式

下面代码能否编译通过？

```rust
fn main() {
    let flag = true;
    let x = if flag { 10 };
    println!("{x}");
}
```

> 参考解析：
> **不能编译（E0317）**。`if` 作为表达式时，如果缺少 `else` 分支，编译器会把隐含的 `else` 视为返回 `()`。而 `if` 分支返回整数 `{integer}`，两分支类型不匹配。只有当 `if` 分支本身也求值为 `()`（纯副作用语句）时才可以省略 `else`。

---

## 题 4：整数溢出在不同构建模式下的表现

在 Rust 中执行 `let x: u8 = 250; let y = x + 10;`：
1. 在 `cargo test`（debug profile）下会发生什么？
2. 在 `cargo run --release` 下默认会发生什么？
3. 如果希望在所有模式下行为完全一致（例如封顶在 255），应该怎么写？

> 参考解析：
> 1. debug 模式下会触发运行时 **panic**（attempt to add with overflow）。
> 2. release 模式下默认不检查溢出，执行**二补码回绕**（结果为 `4`）。
> 3. 应显式调用 `x.saturating_add(10)`（封顶 255），或按需求选 `checked_add` / `wrapping_add` / `overflowing_add`。
