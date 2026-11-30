# 第 02 课：所有权与移动语义（Ownership & Move）

> 预计学习时长：45 分钟 ｜ Rust 2024 Edition ｜ 依赖：纯标准库

## 学习目标

1. 深刻理解 Rust 所有权三条铁律，并用栈/堆内存布局解释为什么 Rust 不需要 GC 也不会出现双重释放（Double Free）。
2. 清晰区分 **Move（移动）**、**Copy（按位浅拷贝）** 与 **Clone（显式深拷贝）** 的语义和性能成本。
3. 理解函数传参、返回值与字段部分移动（Partial Move）的所有权转移机制。
4. 掌握 **RAII 与 `Drop`** 的确定性析构顺序（LIFO）及 `std::mem::drop` / `std::mem::take` 的用途。

---

## 跨语言心智模型对照

| 概念 | C++ | Go / Java / Python | Rust (2024) |
| :--- | :--- | :--- | :--- |
| 堆内存回收 | 手动或智能指针（RAII） | 运行时 GC（不确定时机） | **编译期确定性 RAII（`Drop`）**，无 GC 停顿 |
| 默认赋值语义 | 深拷贝（需 `std::move` 才移动） | 引用浅拷贝（共享同一堆对象） | **默认 Move**（仅实现 `Copy` 的小型值类型按位复制） |
| 移动后访问原变量 | **合法但处于“有效但未指定状态”**（易踩坑） | 不适用 | **编译期直接报错 `E0382`**（Use of moved value） |
| 深拷贝 | 拷贝构造函数（易隐式触发昂贵拷贝） | `.clone()` / `copy.deepcopy` | 必须显式 `.clone()`，性能成本肉眼可见 |

---

## 核心概念精讲

### 1. 所有权三条铁律

1. Rust 中的每个值都有一个唯一的**所有者（Owner）**。
2. 任一时刻，一个值**只能有一个**所有者。
3. 当所有者离开作用域（Scope）时，该值被自动释放（调用 `Drop::drop`）。

### 2. Move 为什么是默认行为？

以 `String` 为例，它在栈上占 3 个字长：`{ ptr, len, capacity }`，真正的字节缓冲区在堆上。

```rust
let s1 = String::from("rust");
let s2 = s1; // 仅复制栈上 24 字节头，同时编译期让 s1 失效（Move）
// println!("{s1}"); // E0382: borrow of moved value: `s1`
```

如果 `s1` 和 `s2` 同时有效，离开作用域时会各自释放同一块堆内存（Double Free）。Rust 的解法极其干脆：**把所有权移交给 `s2`，并在编译期注销 `s1`**——零运行时开销，也不需要 C++ 的“置空指针”。

### 3. Copy vs Clone

- **`Copy`（隐式按位拷贝）**：仅适用于**完全在栈上、无需析构释放资源**的类型（所有整数、浮点、`bool`、`char`、不可变引用 `&T`、全由 `Copy` 类型组成的元组/定长数组）。
  - 互斥铁律：**任何实现了 `Drop` 的类型绝不能实现 `Copy`**。
- **`Clone`（显式拷贝）**：通过 `.clone()` 显式触发，可能涉及堆内存分配。在 Rust 代码评审中，`.clone()` 是一个显式的“此处有拷贝开销”信号。

### 4. 函数传参、返回与部分移动（Partial Move）

- 把非 `Copy` 值传给 `fn consume(s: String)` 会**转移所有权**；把值作为返回值 `-> String` 会把所有权**交回调用方**。
- **部分移动（Partial Move）**：从一个结构体或元组中移走某个非 `Copy` 字段后，整个容器不能再整体使用，但**未被移走的其他字段仍然可以单独访问**！
- **所有权置换利器**：`std::mem::take(&mut x)`（用默认值换出原值）与 `std::mem::replace(&mut x, new_val)`，在需要“从可变引用背后偷出所有权”时极有用。

### 5. 确定性析构（RAII & `Drop`）

- 同一作用域内的局部变量按**声明的逆序（LIFO）**销毁。
- 想提前释放资源（如提前关闭文件/解锁），不能手动调用 `x.drop()`（会触发双释放风险），而是调用标准库函数 `drop(x)`——它的实现极其简单：`pub fn drop<T>(_x: T) {}`（吃掉所有权，函数结束即析构！）。

---

## 常见坑点速查

1. **`E0382: use of moved value`**：非 `Copy` 值被赋值、`for x in vec` 消费、或传给按值接收的函数后又继续使用。
   - 解法思路：真的需要转移所有权吗？多数情况下其实只需要**借用 `&T`**（第 03 课详解），或者确实需要独立副本时显式 `.clone()`。
2. **循环中无意消费集合**：`for s in vec { ... }` 等价于 `vec.into_iter()`，循环结束后 `vec` 已被 move 失效；如果只读遍历，应写 `for s in &vec`。
3. **显式调用 `x.drop()` 报错 `E0040`**：编译器禁止直接调用析构方法，应写 `drop(x)`。

---

## 动手体验示例

```bash
cargo run --manifest-path curriculum/02-ownership-move/examples/Cargo.toml
```

观察栈/堆行为、部分移动（Partial Move）以及 `Drop` 的 LIFO 释放顺序，并试着取消注释 `[反例]` 观察 `E0382`。

## 延伸参考

- [Brown Interactive Rust Book - Ch.4.1 What is Ownership?](https://rust-book.cs.brown.edu/ch04-01-what-is-ownership.html)
- [Rust 语言圣经 - 所有权](https://course.rs/basic/ownership/ownership.html)
