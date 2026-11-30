# 第 04 课：结构体、方法与组合思维（Structs & Methods）

> 预计学习时长：45 分钟 ｜ Rust 2024 Edition ｜ 依赖：纯标准库

## 学习目标

1. 掌握三种结构体形态：**具名字段结构体**、**元组结构体（含 Newtype 模式）** 与 **单元结构体**。
2. 深刻区分 `impl` 方法接收者的三种语义：`&self`（只读借用）、`&mut self`（可变借用）、`self`（消费所有权）。
3. 理解为什么 Rust **没有类继承（Class Inheritance）**，而是通过“字段私有化 + 构造函数 + 组合 + Builder 模式”维持业务不变量。
4. 避开结构体更新语法（`..other`）引发的隐蔽部分移动（Partial Move）陷阱。

---

## 跨语言心智模型对照

| 概念 | Java / C++ / TypeScript | Go | Rust (2024) |
| :--- | :--- | :--- | :--- |
| 数据与行为 | `class` 混合数据、方法与继承 | `struct` + 方法接收者 | **`struct`（纯数据）+ 独立 `impl` 块（行为）**，无继承 |
| 构造函数 | `constructor` / `new` 关键字 | `NewXxx(...)` 约定函数 | 关联函数 `Self::new(...)`（无特殊关键字，可返回 `Option`/`Result`） |
| 字段可见性 | `private` / `protected` / `public` | 首字母大小写 | **默认模块内私有**，`pub` 才对外公开 |
| 类型包装 | 包装类（常伴随堆装箱开销） | `type UserId uint64` | **Newtype `struct UserId(u64)`：编译期强类型，运行时零开销** |

---

## 核心概念精讲

### 1. 三种结构体与 Newtype 模式

```rust
// 1. 具名结构体
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerConfig {
    host: String,
    port: u16,
    max_connections: usize,
}

// 2. 元组结构体 —— Newtype 模式：防止把 Port 和 Timeout(u16) 传反！
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Milliseconds(pub u64);

// 3. 单元结构体（零大小类型 ZST，常用于状态标记/Trait 实现）
pub struct Ready;
```

### 2. 方法接收者：`&self` vs `&mut self` vs `self`

- **`&self`**：只读查询（如 `len(&self)`、`host(&self) -> &str`），调用后对象可继续使用。
- **`&mut self`**：原地修改内部状态（如 `reset(&mut self)`），要求调用方持有可变绑定。
- **`self`（消费自身）**：
  - 典型场景 1：**Builder 链式调用**（`builder.host(...).port(...).build()`）；
  - 典型场景 2：**类型状态机转换（Typestate）** 或 **`into_*` 拆包**（消费旧状态防止重复使用，例如关闭连接后不能再发消息！）。
- **自动引用与解引用（Auto-Ref / Auto-Deref）**：Rust 没有 C++ 的 `->` 运算符，无论是值还是引用，统一用 `.` 调用方法，编译器会自动补齐 `&` / `&mut` / `*`。

### 3. 用私有字段 + 构造器守护不变量（Parse, don't validate）

如果在外部可以随意构造 `Port { value: 0 }`，就得到处判 0。地道 Rust 做法是**字段私有 + `new()` 校验**：

```rust
pub struct NonZeroPort(u16);

impl NonZeroPort {
    pub fn new(port: u16) -> Option<Self> {
        if port == 0 { None } else { Some(Self(port)) }
    }
    pub fn get(self) -> u16 { self.0 }
}
```
只要拿到一个 `NonZeroPort` 实例，**类型系统本身就证明它绝不为 0**。

### 4. `Default` 与 Builder 模式

Rust 不支持函数默认参数与命名参数，因此当结构体配置项超过 3 个时，工程上最常用 **Default + 消费式 Builder 模式**：

```rust
let cfg = ServerConfig::builder("127.0.0.1")
    .port(8080)
    .max_connections(512)
    .build();
```

---

## 常见坑点速查

1. **结构体更新语法 `..base` 的隐蔽 Move**：
   `let u2 = User { active: false, ..u1 };` 中，如果未显式覆盖的字段里包含 `String`（非 `Copy`），那么 `u1` 会发生部分移动，`u1` 整体不能再使用！如果未覆盖字段全是 `Copy`（如 `u16`/`bool`），则 `u1` 依然完整有效。
2. **在 `impl` 里忘记写 `mut`**：消费式 Builder 方法要修改自身字段再返回 `Self`，必须写 `pub fn port(mut self, p: u16) -> Self`。

---

## 动手体验示例

```bash
cargo run --manifest-path curriculum/04-structs-methods/examples/Cargo.toml
```

观察 Newtype、Builder 链式调用、`..base` 的 Copy vs Move 差异以及不变量封装。

## 延伸参考

- [The Rust Programming Language - Ch.5 Using Structs](https://doc.rust-lang.org/stable/book/ch05-00-structs.html)
- [Rust 语言圣经 - 结构体与方法](https://course.rs/basic/compound-type/struct.html)
