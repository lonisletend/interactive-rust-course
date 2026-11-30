# 第 04 课概念微测验（供 Skill 交互提问使用，严禁提前展示参考解析）

## 题 1：消费 `self` 方法的用途

为什么标准库 `std::process::Child::wait(mut self)` 或一个 `Transaction::commit(self)` 方法常设计成按值接收 `self`，而不是 `&mut self`？

> 参考解析：
> 按值接收 `self` 可以在**编译期强制防止“提交/关闭后再次操作”**（Use-After-Commit / Use-After-Close）。调用 `tx.commit()` 后，`tx` 的所有权被消费掉，后续任何试图再调用 `tx.rollback()` 或 `tx.execute()` 的代码都会直接编译报错 `E0382`，无需运行时维护 `is_closed: bool` 标志位。

---

## 题 2：结构体更新语法（`..u1`）后原对象还能用吗？

下面两段代码分别能否编译通过？

```rust
struct Account {
    id: u64,
    email: String,
    active: bool,
}

// 场景 A
let a1 = Account { id: 1, email: String::from("a@x.com"), active: true };
let a2 = Account { email: String::from("b@x.com"), ..a1 };
println!("{}", a1.email);

// 场景 B
let b1 = Account { id: 1, email: String::from("a@x.com"), active: true };
let b2 = Account { active: false, ..b1 };
println!("{}", b1.email);
```

> 参考解析：
> - **场景 A 可以编译**。因为 `a2` 显式提供了新的 `email`，从 `a1` 继承的只有 `id: u64` 和 `active: bool`（均为 `Copy`），所以 `a1` 未发生 Move，完整保留。
> - **场景 B 编译失败（E0382）**。`b2` 通过 `..b1` 继承了非 `Copy` 的 `email: String`，导致 `b1.email` 被移动到了 `b2`，之后不能再访问 `b1.email`。

---

## 题 3：同一结构体允许有多个 `impl` 块吗？为什么？

Rust 允许为同一个 `struct` 写多个 `impl MyStruct { ... }` 块吗？工程上什么场景会这么做？

> 参考解析：
> **允许！** 常见于：
> 1. 按功能模块分组（例如把构造/校验、序列化、核心逻辑分到不同文件或不同 `impl` 块）；
> 2. 结合泛型做**条件实现**（如 `impl<T> Wrapper<T>` 提供通用方法，`impl<T: Display> Wrapper<T>` 只在满足特定 Trait 约束时提供额外方法，第 09 课会深入学）。
