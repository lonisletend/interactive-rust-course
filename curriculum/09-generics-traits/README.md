# 第 09 课：泛型、Trait 与多态（Generics, Traits & Polymorphism）

> 预计学习时长：55 分钟 ｜ Rust 2024 Edition ｜ 依赖：纯标准库

## 学习目标

1. 理解 Rust 泛型的**单态化（Monomorphization）**机制：编译期展开具体类型、零运行时分发开销。
2. 掌握 Trait 的定义、默认方法、Trait Bound（`where` 从句）、`impl Trait` 语法与**孤儿规则（Orphan Rule）**。
3. 彻底分清**静态分发（泛型 / `impl Trait`）**与**动态分发（`&dyn Trait` / `Box<dyn Trait>`）**的权衡，理解胖指针布局与 **dyn-compatibility（对象安全）**。
4. 熟练实现与运用常用标准库 Trait：`Debug` / `Display`、`From` / `Into` / `TryFrom`、`AsRef` 与 `Deref`。

---

## 跨语言心智模型对照

| 概念 | C++ | Go | Java / Python | Rust (2024) |
| :--- | :--- | :--- | :--- | :--- |
| 泛型实现 | 模板实例化（编译期展开，但错误信息常在实例化点爆出） | 字典/GC Shape 混合 | Java 类型擦除（装箱开销）/ Python 动态类型 | **编译期单态化 + 定义点 Trait Bound 检查**（零运行时开销且报错清晰） |
| 接口/抽象 | 抽象基类（虚继承）或 C++20 `concept` | `interface`（隐式鸭子类型） | `interface`（显式 `implements`） / `Protocol` | **`trait`（显式 `impl Trait for Type`）**，可为第三方已有类型扩展新 Trait |
| 动态多态 | `virtual` 函数 + 对象头内嵌 vptr | `interface`（双字胖指针：`tab + data`） | 所有引用类型默认虚表派发 | **`&dyn Trait` / `Box<dyn Trait>`**（双字胖指针：`data_ptr + vtable_ptr`，按需显式开启） |
| 类型转换 | 隐式构造/转换运算符（易出隐蔽 Bug） | 显式类型转换 | 手写 `valueOf`/`from` 静态方法 | 统一标准库 **`From` / `Into` / `TryFrom` / `AsRef`**，零隐式魔法 |

---

## 核心概念精讲

### 1. 静态分发（单态化）vs 动态分发（`dyn Trait`）

- **静态分发（`fn draw<T: Shape>(s: &T)` 或 `fn draw(s: &impl Shape)`）**：
  - 编译器为每个实际传入的具体类型（如 `Circle`、`Rect`）生成一份专用机器码，可被深度内联优化。
  - 缺点：生成代码体积可能略增；且**不能**在一个 `Vec<T>` 里同时存放不同具体类型。
- **动态分发（`&dyn Shape` 或 `Box<dyn Shape>`）**：
  - 引用/指针占 **2 个机器字**（64 位平台上 16 字节：`data_ptr` + `vtable_ptr`）。
  - 运行时通过虚表（vtable）查找方法地址，允许异构集合 `Vec<Box<dyn Shape>>`，减少编译产物膨胀。

### 2. Dyn-Compatibility（对象安全 / Object Safety）

并非所有 Trait 都能写成 `dyn Trait`。要能生成统一签名的 vtable，Trait 必须满足 **dyn-compatibility**（旧称 Object Safety），最核心的两条直觉规则是：
1. **方法不能带有泛型参数**（`fn foo<T>(&self, x: T)` 无法放进固定大小的虚表，因为 `T` 有无穷多种可能）。
2. **方法不能在返回或参数中按值使用 `Self`**（例如 `Clone::clone(&self) -> Self`——编译器只知道 `&dyn Clone`，不知道返回值 `Self` 到底占多少栈字节！）。
3. 关联函数若没有 `self` 接收者，需加 `where Self: Sized` 才能排除出虚表。

### 3. `impl Trait` 的两种位置与孤儿规则

- **参数位置（APIT）**：`fn print_it(x: &impl Display)` 近似于 `fn print_it<T: Display>(x: &T)` 的语法糖（但调用方不能用 turbofish `::<>` 显式指定类型）。
- **返回位置（RPIT）**：`fn make_iter() -> impl Iterator<Item = i32>` 隐藏复杂具体返回类型，且零堆分配。注意：**同一个函数的所有分支必须返回完全相同的单一具体类型**，不能 `if` 返回 `TypeA`、`else` 返回 `TypeB`！
- **孤儿规则（Orphan Rule）**：写 `impl Trait for Type` 时，`Trait` 或 `Type` 至少有一个必须在当前 crate 内定义。若想给外部类型（如 `Vec<String>`）实现外部 Trait（如 `Display`），标准解法是 **Newtype 模式**：`struct Wrapper(Vec<String>);`。

### 4. 必背标准库 Trait 速览

| Trait | 核心用途 | 地道实践 |
| :--- | :--- | :--- |
| `Debug` / `Display` | 调试输出 `{:?}` vs 面向用户的 `{}` | `Debug` 一律 `#[derive(Debug)]`；`Display` 按需手写 |
| `From<T>` / `Into<U>` | 永不失败的值转换 | **只实现 `From<T>`**，标准库 blanket impl 会自动赠送 `Into<U>`！ |
| `TryFrom<T>` / `TryInto<U>` | 可能失败的校验型转换 | 返回 `Result<Self, Self::Error>`，构造合法领域类型神器 |
| `AsRef<T>` | 廉价引用视图转换 | 函数参数写 `impl AsRef<str>` 或 `impl AsRef<Path>`，通吃 `&str`/`String`/`PathBuf` |
| `Deref<Target = T>` | 智能指针解引用强制转换（Deref Coercion） | 主要用于智能指针与透明 Newtype，**切勿滥用 `Deref` 模拟面向对象继承** |

---

## 常见坑点速查

1. **误把非 dyn-compatible Trait 当 `dyn Trait` 用**：例如写 `Box<dyn Clone>` 或给含泛型方法的 Trait 写 `&dyn MyTrait`，会触发 `E0038`。
2. **在 `-> impl Trait` 函数中不同分支返回不同类型**：报 `E0308`（expected `TypeA`, found `TypeB`）。需要多态返回时，要么用 `enum` 枚举包装，要么返回 `Box<dyn Trait>`。
3. **重复实现 `From` 与 `Into`**：永远优先实现 `From<A> for B`，不要手动实现 `Into<B> for A`（除非受旧版孤儿规则极少数限制）。

---

## 动手体验示例

```bash
cargo run --manifest-path curriculum/09-generics-traits/examples/Cargo.toml
```

体验单态化静态分发 vs `&dyn Trait` 胖指针动态分发、`Display` / `From` / `AsRef` / `Deref` 实战，以及取消注释 `[反例]` 观察 `E0038` 与 `E0308`。

## 延伸参考

- [The Rust Programming Language - Ch.10 Generic Types, Traits, and Lifetimes](https://doc.rust-lang.org/stable/book/ch10-00-generics.html)
- [The Rust Reference - Trait Objects (Dyn Compatibility)](https://doc.rust-lang.org/reference/items/traits.html#dyn-compatibility)
- [Rust API Guidelines - Conversions & Ergonomics](https://rust-lang.github.io/api-guidelines/interoperability.html)
