# 第 00 课概念微测验（供 Skill 交互提问使用，严禁提前展示参考解析）

## 题 1：条件判断的隐式真值

下面代码在 C++ / Python / JS 中都常见，在 Rust 中能否编译通过？为什么？

```rust
fn main() {
    let count = 3;
    if count {
        println!("non-empty");
    }
}
```

> 参考解析：
> **不能编译（E0308）**。Rust 要求 `if` / `while` 条件表达式必须是严格的 `bool` 类型，绝不做“非 0 即真”的隐式转换。必须显式写 `if count != 0`。

---

## 题 2：`char` 与 `&str` 及字符串长度

下面两行分别输出什么？

```rust
println!("{}", std::mem::size_of::<char>());
println!("{}", "Rust中".len());
```

> 参考解析：
> 第一行输出 **`4`**（Rust 的 `char` 是 4 字节 Unicode 标量值，不是 C 语言的 1 字节 ASCII）。
> 第二行输出 **`7`**（`str::len()` 返回的是 **UTF-8 字节数**而非字符数：`"Rust"` 占 4 字节，汉字 `'中'` 在 UTF-8 中占 3 字节，共 7 字节；要拿字符数应调用 `"Rust中".chars().count()`，结果为 5）。

---

## 题 3：元组与数组的索引方式

下面两段代码中，哪一段能编译通过？为什么？

```rust
// 片段 A
let t = (10, "hi", true);
let i = 1;
println!("{}", t.i);

// 片段 B
let a = [10, 20, 30];
let i = 1;
println!("{}", a[i]);
```

> 参考解析：
> **片段 B 可以编译，片段 A 编译失败**。
> 元组（Tuple）每个位置的类型可能完全不同，编译器必须在编译期静态知道你在访问第几个元素，因此只能写常量字面量索引 `t.0`、`t.1`，不能用运行时变量 `i` 索引。而数组所有元素同类型，支持运行时 `usize` 变量下标 `a[i]`。

---

## 题 4：模块默认可见性

下面代码能否编译通过？如果不能，最小需要加几个 `pub`？

```rust
mod inner {
    fn secret() -> i32 { 42 }
}

fn main() {
    println!("{}", inner::secret());
}
```

> 参考解析：
> **不能编译（E0603）**。虽然同文件里的 `main` 能看到同级模块 `inner`（因此 `mod inner` 本身不一定需要 `pub`），但模块内部项默认私有，外部无法调用 `inner::secret()`。最小只需给 `fn secret()` 加上 1 个 `pub`：`pub fn secret() -> i32 { 42 }`。
