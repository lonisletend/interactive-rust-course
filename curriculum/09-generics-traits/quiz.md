# 第 09 课概念微测验（供 Skill 交互提问使用，严禁提前展示参考解析）

## 题 1：`&dyn Trait` 与普通引用 `&T` 的内存大小差异

在 64 位平台上，`std::mem::size_of::<&Circle>()` 和 `std::mem::size_of::<&dyn Shape>()` 分别是多少字节？多出来的字节存了什么？

> 参考解析：
> `&Circle` 是 **8 字节**（单个数据指针）；`&dyn Shape` 是 **16 字节**（胖指针 / Fat Pointer），包含两个 8 字节指针：一个指向具体实例的数据地址（`data_ptr`），另一个指向该具体类型对应 `Shape` 实现的虚方法表（`vtable_ptr`，内含方法函数指针、类型大小、对齐与 `drop` 函数指针）。

---

## 题 2：为什么不能写 `Vec<Box<dyn Clone>>`？

`std::clone::Clone` 是标准库最常用的 Trait 之一，为什么尝试构造 `Vec<Box<dyn Clone>>` 会直接编译失败（`E0038`）？

> 参考解析：
> `Clone` 的方法签名是 `fn clone(&self) -> Self;`。对于 Trait Object（`dyn Clone`），调用者在编译期并不知道底层具体类型 `Self` 是什么、在栈上占多少字节，因此无法在栈上为 `clone()` 的按值返回值分配空间。返回按值 `Self` 的 Trait 不满足 **dyn-compatibility（对象安全）**。如果确实需要可克隆的 Trait Object，通常需要定义一个返回 `Box<dyn MyTrait>` 的辅助方法（如 `fn clone_box(&self) -> Box<dyn MyTrait>`）。

---

## 题 3：为什么实现转换时应该写 `impl From<A> for B` 而不是 `impl Into<B> for A`？

标准库同时提供了 `From` 和 `Into`，日常写代码时为什么推荐只实现 `From`？

> 参考解析：
> 标准库中有一条全局 blanket implementation：
> `impl<T, U> Into<U> for T where U: From<T>`。
> 因此只要你实现了 `From<A> for B`，编译器会自动免费为你提供 `Into<B> for A`；反过来，如果你只实现 `Into`，调用 `B::from(a)` 以及依赖 `From` 的 `?` 错误转换都无法工作。

---

## 题 4：`-> impl Trait` 能否根据运行条件返回不同具体类型？

下面函数能否编译通过？如果不能，有哪些合法的改写方案？

```rust
fn pick_display(flag: bool) -> impl std::fmt::Display {
    if flag {
        42_i32
    } else {
        "forty-two"
    }
}
```

> 参考解析：
> **不能编译（E0308）**。返回位置的 `impl Trait` 仍然是**静态分发**，编译器必须推导出**唯一一个**具体返回类型，而 `i32` 与 `&str` 类型不同。
> 合法改写方案有两种：
> 1. 改用动态分发：`Box<dyn std::fmt::Display>`（返回堆分配的 Trait Object）；
> 2. 定义一个静态 `enum`（如 `enum NumOrStr { Num(i32), Str(&'static str) }`）并为其实现 `Display`（零堆分配、性能更优）。
