# 第 03 课：借用、引用与切片（Borrowing & Slices）

> 预计学习时长：50 分钟 ｜ Rust 2024 Edition ｜ 依赖：纯标准库

## 学习目标

1. 掌握 Rust 的核心安全不变量：**共享不可变，可变不共享（Aliasing XOR Mutability）**。
2. 用 **R / W / O（读 / 写 / 所有权）权限模型**（借鉴 Brown Rust Book）直观推理借用检查器为何放行或拒绝一段代码。
3. 理解 **NLL（非词法生命周期）**、**重借用（Reborrow）** 与 **分片可变借用（`split_at_mut`）**。
4. 熟练使用字符串切片 `&str` 与数组/向量切片 `&[T]`，理解为什么函数参数优先接收 `&str` / `&[T]` 而不是 `&String` / `&Vec<T>`。

---

## 跨语言心智模型对照

| 问题场景 | C++ / Go / Java | Rust (2024) |
| :--- | :--- | :--- |
| 迭代容器时同时 `push` 扩容 | C++ 迭代器失效（UB/崩溃）；Java `ConcurrentModificationException`；Go 静默读旧底层数组或竞态 | **编译期直接拦截（`E0502`）** |
| 空指针 / 悬垂引用 | C++ 悬垂指针 UB；Go/Java `NullPointerException` | **引用永远非空且有效**，悬垂引用在编译期报 `E0597` / `E0106` |
| 并发数据竞争 | 靠程序员自觉加锁 + 运行时竞态检测器 | **同一套借用规则从源头消灭数据竞争** |

---

## 核心概念精讲

### 1. 一句话核心铁律：Aliasing XOR Mutability

在任意时刻，对同一份数据，你只能二选一：
- **任意数量的不可变引用（`&T`，共享只读）**，或者
- **至多一个可变引用（`&mut T`，独占可写）**。

> 可以把它类比为**编译期的读写锁（RwLock）**：允许多个读者同时读，或者一个写者独占写，绝不允许读写同时发生，且没有任何运行时锁开销！

### 2. R / W / O 权限模型（看懂借用检查器的金钥匙）

每个变量（路径）在任意代码点都有三种权限：**R（读）**、**W（写）**、**O（所有权）**。
- 当创建不可变借用 `let r = &v;` 时：
  - `v` 暂时失去 **W** 和 **O**（保留 **R**）；
  - `*r` 获得 **R**。
- 当创建可变借用 `let r = &mut v;` 时：
  - `v` 暂时失去 **R / W / O**（完全冻结，不能读也不能写）；
  - `*r` 获得 **R** 和 **W**。
- **NLL（Non-Lexical Lifetimes）**：借用并不是活到大括号 `}` 结束，而是**活到该引用最后一次被使用之后立即结束**！权限随之立刻归还给原变量。

```rust
let mut v = vec![1, 2, 3];
let first = &v[0];       // v 暂时失去 W/O
println!("{first}");     // first 最后一次使用，借用在此结束！
v.push(4);               // v 恢复 W 权限，合法！
```

### 3. 为什么需要切片（`&str` 与 `&[T]`）？

切片是指向连续内存区间的**胖指针（Fat Pointer：`{ ptr, len }`）**，不拥有数据，零堆分配：
- `&String` → 通过解引用强制转换（Deref Coercion）可自动变为 `&str`；字符串字面量本身也是 `&str`。因此**接收只读文本的参数几乎总是写 `&str`**，能同时兼容 `String`、`&String`、字面量、子切片。
- 同理，接收只读序列的参数优先写 **`&[T]`** 而非 `&Vec<T>`，可同时接受 `Vec`、定长数组 `[T; N]` 和任意子切片。
- **注意 UTF-8 边界**：`&s[0..3]` 按**字节**切片，如果切在多字节 UTF-8 字符（如中文占 3 字节）中间会运行时 panic。安全做法是使用 `.split_whitespace()`、`.char_indices()` 或 `.strip_prefix()` 等字符感知 API。

### 4. 如何同时可变借用同一切片的两部分？

编译器知道结构体不同字段互不重叠（`&mut s.a` 和 `&mut s.b` 可同时存在），但编译器无法在编译期验证任意两个下标 `i != j`，因此 `&mut slice[i]` 和 `&mut slice[j]` 不能同时借用。
标准库提供了安全拆分方法：**`slice.split_at_mut(mid)`**（返回 `(&mut [T], &mut [T])`）和 `slice.swap(i, j)`。

---

## 常见坑点速查

1. **`E0502: cannot borrow x as mutable because it is also borrowed as immutable`**：常出现在“拿着 `&v[0]` 的同时又想 `v.push(...)`”。解法：调整代码顺序利用 NLL 缩短不可变引用生命周期，或复制所需的小值（如 `i32`）。
2. **`E0597: borrowed value does not live long enough`**：试图返回指向函数局部变量的引用（悬垂引用）。解法：返回拥有所有权的类型（如 `String` / `Vec<T>`），或者返回源自输入参数的切片。
3. **结构体整体可变借用冲突**：在方法内借用整个 `self` 时冲突，拆成直接借用独立字段 `&self.a` 和 `&mut self.b` 往往迎刃而解。

---

## 动手体验示例

```bash
cargo run --manifest-path curriculum/03-borrowing-slices/examples/Cargo.toml
```

体验 NLL、结构体分字段借用、`split_at_mut` 与 `&str` 切片，并取消注释 `[反例]` 观察 `E0502` / `E0499`。

## 延伸参考

- [Brown Interactive Rust Book - Ch.4.2 References and Borrowing](https://rust-book.cs.brown.edu/ch04-02-references-and-borrowing.html)
- [Rust 语言圣经 - 引用与借用](https://course.rs/basic/ownership/borrowing.html)
