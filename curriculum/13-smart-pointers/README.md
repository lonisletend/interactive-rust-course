# 第 13 课：智能指针与内部可变性（Smart Pointers & Interior Mutability）

> 预计学习时长：50 分钟 ｜ Rust 2024 Edition ｜ 依赖：纯标准库

## 学习目标

1. 理解 Rust 智能指针的核心机制：**拥有数据所有权 + 实现 `Deref` 与 `Drop` Trait**，以及编译器自动完成的 **Deref 强制转换（Deref Coercion）**。
2. 掌握 `Box<T>`（单一所有权堆分配与递归类型）、`Rc<T>`（单线程共享所有权）与 `Arc<T>`（跨线程原子引用计数）的适用边界。
3. 彻底理解**内部可变性（Interior Mutability）**模式，掌握 `Cell<T>`（按值拷贝）与 `RefCell<T>`（运行期借用检查）的取舍，以及经典组合 `Rc<RefCell<T>>`。
4. 学会使用 `Weak<T>` 打破引用计数循环引用，杜绝内存泄漏。
5. 掌握 `Cow<'a, T>`（Clone-on-Write）实现“读路径零分配、写路径按需克隆”的高性能 API。

---

## 跨语言心智模型对照

| 概念 | C++ | Go / Java / Python | Rust (2024) |
| :--- | :--- | :--- | :--- |
| 独占堆指针 | `std::unique_ptr<T>` | 无显式等价物（全由 GC 托管） | **`Box<T>`**：零额外开销，离开作用域自动释放 |
| 单线程引用计数 | 无线程不安全标准版本（常直接用 `shared_ptr`） | Python `PyObject` 引用计数（受 GIL 保护） | **`Rc<T>`**：非原子计数，极快，编译期禁止跨线程发送 |
| 跨线程引用计数 | `std::shared_ptr<T>`（原子计数） | GC 追踪可达性 | **`Arc<T>`**：原子引用计数（Atomic Reference Counted），可安全跨线程共享只读数据 |
| 弱引用破环 | `std::weak_ptr<T>` | Java `WeakReference` / Python `weakref` | **`Weak<T>`**（`rc::Weak` / `sync::Weak`），需 `.upgrade()` 临时升级为 `Option<Rc/Arc<T>>` |
| 内部可变性 | `mutable` 成员（不检查别名冲突） | 对象引用默认处处可变 | **`Cell<T>` / `RefCell<T>`**：在 `&self` 下受控地实现可变性，且绝不破坏内存安全 |
| 写时复制 | 手写 CoW 包装 | 字符串/切片常隐式分配 | **`Cow<'a, T>`**：显式表达 `Borrowed`（零拷贝）或 `Owned`（已分配） |

---

## 核心概念精讲

### 1. 什么是智能指针？`Deref` 与 `Drop`

普通引用（`&T`）只**借用**数据；智能指针（如 `Box<T>`、`Rc<T>`、`String`、`Vec<T>`）通常**拥有**它们指向的数据，并附带元数据（如容量或引用计数）。它们共同依赖两个关键 Trait：
- **`Deref` / `DerefMut`**：允许通过 `*` 解引用，并触发 **Deref Coercion**——例如函数需要 `&str` 时，传入 `&Box<String>` 或 `&Rc<String>` 会被编译器自动连续解引用为 `&str`。
- **`Drop`**：值离开作用域时自动执行确定性资源清理（RAII），如释放堆内存、递减引用计数或解锁。

### 2. `Box<T>`、`Rc<T>` 与 `Arc<T>` 的选择矩阵

- **`Box<T>`**：独占堆分配。三大高频场景：
  1. 定义编译期大小未知的**递归类型**（如链表、树、AST）。
  2. 转移大结构体所有权时避免栈上大块内存拷贝（只移动 8 字节指针）。
  3. 配合 Trait 对象实现动态分发（`Box<dyn Trait>`）。
- **`Rc<T>`**：单线程多所有权（如 DAG 图节点、UI 共享配置）。调用 `Rc::clone(&rc)` 只做整数 `+1`，绝不深拷贝底层数据（推荐写 `Rc::clone(&x)` 而非 `x.clone()`，让读者一眼看出这是廉价的引用计数递增）。
- **`Arc<T>`**：`Rc<T>` 的线程安全版本，使用 CPU 原子指令维护计数，因此开销略高于 `Rc<T>`；跨线程共享只读配置或配合锁（`Arc<Mutex<T>>`）时必用。

> **关键点**：`Rc<T>` 与 `Arc<T>` 默认只提供对内部数据的**不可变引用 `&T`**。如果允许多个所有者同时直接拿到 `&mut T`，就会违反“别名与可变性不可共存”铁律。要在共享所有权下修改数据，必须引入**内部可变性**（单线程 `RefCell`/`Cell`，多线程 `Mutex`/`RwLock`/原子类型）。

### 3. 内部可变性：`Cell<T>` vs `RefCell<T>`

| 维度 | `Cell<T>` | `RefCell<T>` |
| :--- | :--- | :--- |
| 适用类型 | 主要用于 `T: Copy`（或用 `take`/`replace`） | 任意类型 `T`（如 `Vec`、`HashMap`、`String`） |
| 借用检查时机 | 无借用（不暴露内部引用），**永不 panic** | **运行期**动态计数检查，违反借用规则会 **panic** |
| 性能开销 | 几乎为零（无额外计数标志） | 多一个 `isize` 借用计数器，每次借用有极小分支开销 |
| 线程安全 | `!Sync`（仅单线程） | `!Sync`（仅单线程） |

经典单线程共享可变组合：**`Rc<RefCell<T>>`**——外层 `Rc` 解决“多个所有者共享”，内层 `RefCell` 解决“运行期受控可变”。

### 4. `Weak<T>` 破除循环引用

引用计数存在一个与生俱来的问题：**如果 `A` 强引用 `B`，`B` 又强引用 `A`，即使外部句柄全离开作用域，两者强计数仍为 1，内存永远无法释放（Memory Leak）**。

标准解法是用所有权层级区分强弱引用：
- **父节点持有子节点**：`Rc<Node>`（强引用，决定子节点生死）。
- **子节点回指父节点**：`Weak<Node>`（弱引用，通过 `Rc::downgrade(&parent)` 创建，**不增加强引用计数**）。
- 访问父节点时调用 `weak.upgrade() -> Option<Rc<Node>>`：如果父节点还活着就临时拿到强引用，已释放则安全返回 `None`，绝不会出现悬垂指针。

### 5. `Cow<'a, T>`（Clone-on-Write）

在文本清洗、URL 解码、配置覆盖等场景中，95% 的输入其实不需要修改。如果函数签名返回 `String`，即使原样返回也会被迫分配堆内存；如果返回 `&str`，需要修改时又无法存放新字符串。

`std::borrow::Cow<'a, str>` 完美两全其美：
```rust
pub enum Cow<'a, B: ?Sized + ToOwned> {
    Borrowed(&'a B),          // 无需修改：零分配，直接借用输入
    Owned(<B as ToOwned>::Owned), // 需要修改：按需分配堆内存
}
```

---

## 常见坑点速查

1. **同一作用域内对 `RefCell` 重复 `borrow_mut()` 或读写冲突**：编译期完全不报错，运行期直接 `panic!("already borrowed: BorrowMutError")`！务必让 `Ref` / `RefMut` 守卫的生命周期尽可能短（必要时用 `{ ... }` 代码块或显式 `drop(guard)` 尽早归还借用）。
2. **把 `Rc<T>` / `RefCell<T>` 误用于多线程**：编译器会立刻抛出 `E0277`（`Rc<T>` cannot be sent between threads safely）。跨线程请分别升级为 `Arc<T>` 与 `Mutex<T>` / `RwLock<T>`（第 14–15 课详讲）。
3. **误以为 Rust 能阻止所有内存泄漏**：Rust 保证**内存安全（无悬垂、无 UAF、无数据竞争）**，但 `Rc` 循环引用或 `std::mem::forget` 仍会造成内存泄漏（属于 Safe Rust 允许的范畴）。树/图中的回指边务必使用 `Weak<T>`。
4. **`Cow` 过早调用 `.to_mut()`**：一旦对 `Cow::Borrowed` 调用 `.to_mut()` 或 `.into_owned()`，就会立即触发克隆分配；应先检查是否真的需要修改，再决定走 `Borrowed` 还是 `Owned` 分支。

---

## 动手体验示例

```bash
cargo run --manifest-path curriculum/13-smart-pointers/examples/Cargo.toml
```

观察 `Box` 递归结构与 Deref Coercion、`Rc` 引用计数变化、`Cell`/`RefCell` 内部可变性、`Weak` 破环释放日志（`Drop` 确实触发）以及 `Cow` 的零拷贝分支判定。

## 延伸参考

- [The Rust Programming Language - Ch.15 Smart Pointers](https://doc.rust-lang.org/stable/book/ch15-00-smart-pointers.html)
- [Rust 标准库文档 - `std::borrow::Cow`](https://doc.rust-lang.org/std/borrow/enum.Cow.html)
- [Rust 语言圣经 - 智能指针](https://course.rs/advance/smart-pointer/intro.html)
