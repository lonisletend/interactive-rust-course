# 第 11 课：闭包与迭代器（零成本抽象）

> 预计学习时长：45 分钟 ｜ Rust 2024 Edition ｜ 依赖：纯标准库

## 学习目标

1. 理解 Rust 闭包的本质（编译器生成的匿名结构体 + Trait 实现）以及 **`Fn` / `FnMut` / `FnOnce`** 三大 Trait 的继承层次。
2. 彻底分清 `move` 关键字的作用：它只决定“如何**捕获**环境变量”，不决定闭包实现了哪个 `Fn*` Trait。
3. 能够为自定义类型实现 `Iterator` Trait，并免费复用标准库 70+ 个适配器与消费者方法。
4. 掌握**惰性求值（Lazy Evaluation）**适配器链、三种遍历方式（`iter` / `iter_mut` / `into_iter`）以及 `collect::<Result<Vec<_>, _>>()` 短路收集技巧。

---

## 跨语言心智模型对照

| 概念 | C++ | Go | Java / Python | Rust (2024) |
| :--- | :--- | :--- | :--- | :--- |
| 闭包捕获 | `[&]` / `[=]` 显式捕获列表，容易悬垂 | 捕获变量自动逃逸到堆 | Java 要求 effectively final / Python 动态闭包 | **编译器按最小权限自动推断捕获**（`&T` → `&mut T` → `T`），`move` 强制接管所有权 |
| 函数类型抽象 | `std::function`（类型擦除、可能堆分配） | `func(...)` 闭包值 | `Function<T,R>` / `Callable` | **`Fn` / `FnMut` / `FnOnce`** 泛型单态化，编译期完全内联 |
| 流式数据处理 | C++20 `std::ranges` | 多数靠手写 `for` 循环（1.23 起有 `iter.Seq`） | Java `Stream`（装箱开销）/ Python 生成器（解释开销） | **`Iterator` 惰性链式状态机**，零中间集合分配，LLVM 编译后与手写循环同速 |

---

## 核心概念精讲

### 1. 闭包的底层原理与 `Fn` / `FnMut` / `FnOnce`

每个 Rust 闭包在编译期都会被翻译成一个**独一无二的匿名结构体**（字段就是它捕获的环境变量），并由编译器自动实现尽可能多的 `Fn*` Trait：

```
Fn(&self)  ──继承──▶  FnMut(&mut self)  ──继承──▶  FnOnce(self)
```

- **`FnOnce`**（最宽松的约束，任何闭包都实现）：调用时可能**消费（移走）**捕获的环境值，至少能调用一次。
- **`FnMut`**：调用时可能**修改**捕获的环境值（需要 `&mut`），可多次调用。
- **`Fn`**（最严格的约束）：只以不可变借用读取环境（或根本不捕获），可并发、多次调用。

**黄金设计原则**：
- **编写高阶函数参数时**：按需声明**最宽松**的约束（只需调用一次就写 `FnOnce`，需多次调用且允许调用方带状态就写 `FnMut`，只有在多线程共享或必须不可变时才写 `Fn`）。
- **`move` 的真相**：`move |x| x + n` 只是强制把 `n` 的所有权移入闭包结构体中。如果闭包体内只读取 `n` 而不移走它，这个 `move` 闭包依然实现了 **`Fn`**，可以被调用任意次！

### 2. 自定义 `Iterator`

标准库 `Iterator` Trait 只有一个必须实现的方法 `next`：

```rust
pub trait Iterator {
    type Item;
    fn next(&mut self) -> Option<Self::Item>;
    // 其余 70+ 方法（map, filter, take, fold, collect...）全部自带默认实现！
}
```

只要为自己的结构体实现 `type Item` 和 `next(&mut self)`，它立刻能无缝接入整个 Rust 迭代器生态。

### 3. 惰性适配器链与零成本抽象

迭代器方法分为两类：
- **适配器（Adapters，惰性）**：如 `.map()`、`.filter()`、`.filter_map()`、`.flat_map()`、`.enumerate()`、`.zip()`、`.take()`、`.skip()`。调用它们**不会立即遍历数据**，也不会分配中间 `Vec`，仅仅构造一个轻量的嵌套结构体。
- **消费者（Consumers，驱动执行）**：如 `.collect()`、`.sum()`、`.fold()`、`.count()`、`.any()`、`.all()`、`.find()`。只有消费者反复拉取 `next()` 时，整条流水线才真正逐元素流转！

### 4. 三种迭代与 `collect` 魔法

- `vec.iter()` → 产出 `&T`（借用集合）
- `vec.iter_mut()` → 产出 `&mut T`（可变借用修改元素）
- `vec.into_iter()` → 产出 `T`（消费集合，移走所有权；`for x in vec` 默认调用它）
- **短路收集 `Result` / `Option`**：
  如果迭代器产出 `Result<T, E>`，直接 `.collect::<Result<Vec<T>, E>>()` 会把所有 `Ok(v)` 收集成 `Ok(Vec<T>)`，且一旦遇到**第一个 `Err(e)`** 就**立即停止迭代并短路返回 `Err(e)`**！

---

## 常见坑点速查

1. **写了适配器链却忘了消费者**：例如 `v.iter().map(|x| println!("{x}"));`——什么都不会打印（编译器会报 `unused Map that must be used` 警告）。有副作用的遍历应写 `for` 循环，变换数据用 `.map(...).collect()`。
2. **在管道中间过度 `.collect::<Vec<_>>()`**：每多一次中间 `collect` 就多一次堆内存分配与遍历，应尽量把 `.filter().map().take()` 串成单条惰性流水线。
3. **误以为 `move` 闭包只能调用一次**：只有闭包体**消耗（move out）**了被捕获的非 `Copy` 值（如 `drop(s)` 或直接返回 `s`）时才退化为仅 `FnOnce`。

---

## 动手体验示例

```bash
cargo run --manifest-path curriculum/11-closures-iterators/examples/Cargo.toml
```

体验 `Fn`/`FnMut`/`FnOnce` 行为差异、`move` 闭包多次调用、自定义斐波那契 `Iterator`、惰性求值打印追踪与 `collect::<Result<Vec<_>, _>>()` 短路解析。

## 延伸参考

- [The Rust Programming Language - Ch.13 Functional Language Features: Iterators and Closures](https://doc.rust-lang.org/stable/book/ch13-00-functional-features.html)
- [std::iter::Iterator 文档](https://doc.rust-lang.org/std/iter/trait.Iterator.html)
