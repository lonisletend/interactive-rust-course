# 第 23 课概念微测验（供 Skill 交互提问使用，严禁提前展示参考解析）

## 题 1：`unsafe` 块里会关闭借用检查器吗？

下面代码把借用冲突放进了 `unsafe { ... }` 块里，它能通过编译吗？为什么？

```rust
fn main() {
    let mut x = 10;
    unsafe {
        let r1 = &x;
        let r2 = &mut x;
        println!("{r1} {r2}");
    }
}
```

> 参考解析：
> **不能编译（E0502）**。`unsafe` 块**绝对不会**关闭借用检查器或类型系统！它只解锁 5 种特定操作（解引用裸指针、调用 `unsafe fn`/FFI、访问 `static mut`、实现 `unsafe trait`、访问 `union` 字段）。普通的 `&x` 与 `&mut x` 仍受借用检查器严格管控。

---

## 题 2：为什么 Rust 2024 要求在 `unsafe fn` 内部也必须显式写 `unsafe { ... }`？

既然函数签名都已经写了 `pub unsafe fn foo(...)`，为什么还要在里面再包一层 `unsafe { ... }`？

> 参考解析：
> 因为 `unsafe fn` 表达的是**“调用契约”**（调用方必须满足前置条件），而 `unsafe { ... }` 表达的是**“不安全操作的具体发生点”**。
> 如果一个 50 行的 `unsafe fn` 整个函数体都隐式处于 unsafe 状态，那么里面某一行不小心多写了一个裸指针解引用或调了一个额外 `unsafe fn` 时，编译器不会给任何提示。Rust 2024 默认启用 `unsafe_op_in_unsafe_fn`，强制精确圈出每一处危险操作并配写 `// SAFETY:` 注释，大幅降低审阅和维护心智负担。

---

## 题 3：下面两段代码各自隐藏着什么致命 UB 陷阱？

```rust
// 陷阱 A：
let ptr = CString::new("hello").unwrap().as_ptr();
unsafe { libc_puts(ptr); }

// 陷阱 B：
let s: &[u8] = unsafe { std::slice::from_raw_parts(std::ptr::null(), 0) };
```

> 参考解析：
> - **陷阱 A（悬垂指针 / Use-After-Free）**：`CString::new("hello").unwrap()` 创建的是一个临时值，在这行语句分号结束时就会立刻被 `Drop` 释放内存；随后把 `ptr` 传给 `libc_puts` 时，指针已经指向已释放内存！正确写法是先用 `let c_str = CString::new("hello").unwrap();` 延长生命周期，再传 `c_str.as_ptr()`。
> - **陷阱 B（违反非空前置条件）**：即使长度 `len == 0`，`std::slice::from_raw_parts` 的契约依然严格要求指针**非空且对齐**（因为 Rust 对空切片引用也有非空 Niche 优化假设！）。传 `ptr::null()` 构成直接 UB；遇到 `len == 0` 应先短路返回 `&[]` 或使用 `NonNull::dangling().as_ptr()`。

---

## 题 4：在 FFI 函数 `#[unsafe(no_mangle)] pub extern "C" fn` 里为什么绝对不能让 Rust `panic!` 逃逸出去？

> 参考解析：
> Rust 的 panic 栈展开（unwinding）机制与 C ABI 不兼容；让 Rust panic 跨越 `extern "C"` 边界展开到 C 调用栈中是**未定义行为（UB）**（在较新 Rust 中 `"C"` ABI 遇 panic 会触发强制 abort，而 `"C-unwind"` 才允许跨语言展开）。
> 工程上导出给 C 的函数应尽量编写无 panic 逻辑（如用 `checked_*`/`wrapping_*`、显式空指针判断返回错误码），必要时在边界用 `std::panic::catch_unwind` 兜底转换错误码。
