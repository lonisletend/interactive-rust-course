# 第 14 课概念微测验（供 Skill 交互提问使用，严禁提前展示参考解析）

## 题 1：为什么 `RefCell<i32>` 是 `Send` 却不是 `Sync`？

下面两行断言哪一行能通过编译，哪一行会编译报错？请从内存安全角度解释原因。

```rust
use std::cell::RefCell;

fn assert_send<T: Send>() {}
fn assert_sync<T: Sync>() {}

fn check() {
    assert_send::<RefCell<i32>>(); // (A)
    assert_sync::<RefCell<i32>>(); // (B)
}
```

> 参考解析：
> **(A) 通过编译，(B) 编译报错（E0277）**。
> - `RefCell<i32>` 是 **`Send`**：把整个 `RefCell` 的**唯一所有权**从线程 A 移交给线程 B 后，线程 A 不再持有访问权，同一时刻依然只有一个线程操作它内部的非原子借用计数器，完全安全。
> - `RefCell<i32>` **不是 `Sync`**：如果允许多个线程同时持有 `&RefCell<i32>`，它们就可以并发调用 `.borrow()` / `.borrow_mut()`，对内部的非原子 `Cell<isize>` 借用计数器产生数据竞争（未定义行为）。

---

## 题 2：`Arc<RefCell<i32>>` 能否跨线程发送？

既然 `Arc` 是线程安全的引用计数，`RefCell<i32>` 又是 `Send`，那么把 `Arc<RefCell<i32>>` 传给 `std::thread::spawn` 能通过编译吗？

> 参考解析：
> **不能通过编译（E0277）**！
> 标准库对 `Arc<T>` 的约束是：`impl<T: Send + Sync> Send for Arc<T>`（同时要求 `T: Send` **且** `T: Sync`）。
> 原因很直观：一旦你把 `Arc::clone(&x)` 送到另一个线程，两个线程就同时拿到了指向内部 `T` 的共享引用 `&T`。因为 `RefCell<i32>` 不是 `Sync`，允许跨线程共享就会引发数据竞争！跨线程共享可变状态必须使用 `Arc<Mutex<i32>>` 或 `Arc<RwLock<i32>>`。

---

## 题 3：为什么 `parallel_map_in_place` 需要 `F: Sync`，而不需要 `F: Send`？

在下面函数签名中，多个作用域线程共同调用闭包 `f` 处理各自的可变切片分片：
```rust
pub fn parallel_map_in_place<T, F>(data: &mut [T], num_threads: usize, f: F)
where
    T: Send,
    F: Fn(&mut T) + Sync,
```
为什么这里只约束 `F: Sync` 就能把 `&F` 发送给所有工作线程？

> 参考解析：
> 根据黄金等价定理：**`F: Sync ⟺ &F: Send`**。
> 在 `thread::scope` 内部，主线程保留了 `f` 的所有权，只是把不可变引用 `f_ref: &F` 复制并发送（`move`）到各个子线程。只要 `F: Sync`，`&F` 就自动满足 `Send`，可以被任意数量的子线程安全共享调用。

---

## 题 4：`thread::scope` 的安全底线是什么？

为什么 `thread::spawn` 必须要求闭包满足 `'static`，而 `thread::scope` 可以放宽这个限制、直接借用栈上局部变量？

> 参考解析：
> `thread::spawn` 启动的是“脱离父作用域生命周期”的自由线程，编译器无法在编译期确定它何时结束，若允许借用局部栈变量就会面临悬垂引用风险。
> 而 `thread::scope(|s| { ... })` 在 API 内部强保证：**在 `scope` 函数返回之前，所有通过 `s.spawn(...)` 创建的线程必定已经全部执行完毕并 join**。因此子线程的存活时间严格嵌套在外部借用生命周期之内，绝不会产生悬垂引用。
