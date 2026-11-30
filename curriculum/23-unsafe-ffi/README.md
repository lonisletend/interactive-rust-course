# 第 23 课：Unsafe Rust 与 FFI 边界（Unsafe Rust & FFI）

> 预计学习时长：55 分钟 ｜ Rust 2024 Edition ｜ 依赖：纯标准库

## 学习目标

1. 破除最大误解：**`unsafe` 不会关闭借用检查器**，它只解锁 5 种需要由程序员手动担保不变量的底层超能力。
2. 掌握裸指针（`*const T` / `*mut T`）与 `&raw const` / `&raw mut` 的正确用法，理解**健全性（Soundness）**与安全抽象封装原则。
3. 掌握 **Rust 2024 Edition** 中针对 `unsafe` 的三项重大安全升级：`unsafe_op_in_unsafe_fn`、`unsafe extern "C"` 与 `#[unsafe(no_mangle)]`。
4. 编写符合工程规范的 `# Safety` 文档与 `// SAFETY:` 注释，并完成基于 `CStr` / `CString` / `#[repr(C)]` 的 C ABI 互操作实战。

---

## 跨语言心智模型对照

| 概念 | C / C++ | Go (cgo) / Java (JNI/FFM) | Rust (2024) |
| :--- | :--- | :--- | :--- |
| 内存安全边界 | 整份代码库默认都是“unsafe”，任何地方都可能触发 UB | 运行时 GC 兜底，但跨越 cgo/JNI 边界需要额外桥接开销 | **默认 100% Safe**，把危险操作严格圈禁在极小的 `unsafe` 块内，对外提供零开销安全抽象 |
| 空指针与别名检查 | 指针可空、可悬垂、可任意别名 | 引用可能为 `nil`/`null` | Safe 引用永不为空且满足独占/共享规则；裸指针 `*const T`/`*mut T` 允许为空但**解引用必须进 `unsafe`** |
| C ABI 互操作 | 原生直接调用 | 需要 cgo 切换栈或 JNI 胶水层，性能损耗明显 | **零成本直接调用 C ABI**（`unsafe extern "C"` + `#[repr(C)]`），无运行时桥接税 |

---

## 核心概念精讲

### 1. Unsafe 的 5 种超能力（且仅此 5 种）

进入 `unsafe { ... }` 块后，借用检查器、生命周期检查、类型检查**全部照常运行**！你只是额外获得了以下 5 项权限：

1. **解引用裸指针**（`*const T` 和 `*mut T`）。
2. **调用 `unsafe fn`**（包括调用外部 FFI 函数）。
3. **访问或修改可变静态变量**（`static mut`——在 Rust 2024 中已禁止直接对 `static mut` 取普通引用 `&`/`&mut`，必须使用 `&raw const`/`&raw mut` 或改用原子类型/`OnceLock`）。
4. **实现 `unsafe trait`**（如 `Send`、`Sync`、`GlobalAlloc`）。
5. **访问 `union` 的字段**（编译器无法知道联合体当前活跃的是哪个字段）。

> **核心原则**：任何未定义行为（UB，如解引用空/悬垂指针、违反可变引用独占别名规则、读取未初始化内存、产生非法枚举判别值）在 Safe 代码中都是**绝对禁止**的。

### 2. Rust 2024 Edition 的三大 `unsafe` 新语法（必考重点！）

Rust 2024 对 `unsafe` 语法做了大幅收紧，让“哪里承担了安全责任”一目了然：

1. **`unsafe fn` 内部默认不再隐式处于 `unsafe` 块中（`unsafe_op_in_unsafe_fn`）**：
   - 在旧版 Rust 中，只要函数标了 `unsafe fn`，函数体里随便解引用裸指针都不会提醒。
   - 在 **Rust 2024** 中，`unsafe fn` 仅表示“**调用方**必须满足前置条件”，函数体内部执行不安全操作时，**必须显式套一层 `unsafe { ... }` 并写清 `// SAFETY:` 注释**！
   ```rust
   /// # Safety
   /// `ptr` 必须非空、对齐且指向已初始化的 `i32`。
   pub unsafe fn read_i32(ptr: *const i32) -> i32 {
       // Rust 2024：即使在 unsafe fn 内，解引用仍需显式 unsafe 块！
       // SAFETY: 调用方已根据 # Safety 契约保证 ptr 有效、对齐且已初始化。
       unsafe { *ptr }
   }
   ```
2. **外部块必须写成 `unsafe extern "C" { ... }`**（替代旧版 `extern "C"`）：
   - 声明外部符号本身就有签名写错导致 UB 的风险，因此 2024 版要求整个块标注 `unsafe extern "C"`。
   - 块内函数默认是 `unsafe fn`；只有当你担保某个外部函数对所有输入都绝对安全时，才可显式标 `safe fn`。
3. **`#[unsafe(no_mangle)]`**（替代旧版 `#[no_mangle]`）：
   - 禁用符号名修饰可能导致链接期与全局其他同名符号冲突（触发 UB），因此在 Rust 2024 中必须写成 `#[unsafe(no_mangle)]`。

### 3. 裸指针、Soundness（健全性）与安全抽象封装

- **创建裸指针是 Safe 的，只有解引用才是 Unsafe**：
  - 优先使用 `&raw const x` / `&raw mut x`（而非先借用 `&mut x as *mut T`），避免在不需要引用的地方短暂制造违反别名规则的临时引用。
- **什么是 Soundness（健全性）？**
  - 一个对外暴露 Safe API 的函数/类型，如果**无论调用方从 Safe 代码传入什么参数、按什么顺序调用，都绝不可能触发 UB**，它就是 **Sound（健全的）**。
  - 标准库的 `Vec<T>`、`String`、`slice::split_at_mut` 内部都使用了大量 `unsafe`，但它们在模块边界上严守不变量（例如先校验 `mid <= self.len()` 再切分裸指针），从而对外提供 100% 安全的接口。
- **工程注释铁律**：
  - 每个 `pub unsafe fn` 必须写 `/// # Safety` 文档段，写明调用方的所有前置条件；
  - 每个 `unsafe { ... }` 块正上方必须写 `// SAFETY: ...` 注释，逐条论证为何这些前置条件在此刻必然成立。

### 4. C ABI 与 FFI 互操作实战

- **字符串转换**：Rust `&str` 是 UTF-8 且**不以 `\0` 结尾**（内部甚至可含 `\0`）；C 字符串 `const char*` 以 `\0` 结尾且不保证合法 UTF-8：
  - **Rust -> C**：`CString::new(s)`（若内部含 `\0` 则返回 `Err`），用 `.as_ptr()` 传给 C（注意 `CString` 本身必须活得比裸指针长！）。
  - **C -> Rust**：先检查 `!ptr.is_null()`，再在 `unsafe` 中调用 `CStr::from_ptr(ptr)`，通过 `.to_bytes()` 或 `.to_str()` 安全读取。
- **结构体布局**：跨 FFI 传递的结构体必须标注 `#[repr(C)]`，强制按 C 编译器规则排布字段。
- **严禁跨 FFI 边界 Panic Unwind**：导出给 C 调用的 `extern "C" fn` 一旦发生 panic 展开到 C 栈帧就是直接 UB，必须用无 panic 逻辑或 `std::panic::catch_unwind` 防护。

---

## 常见坑点速查

1. **把空指针传给 `slice::from_raw_parts(ptr, 0)`**：即使 `len == 0`，传入 `std::ptr::null()` 在 Rust 中也是**立即 UB**（`from_raw_parts` 要求指针永远非空且对齐）！处理空长度时必须先判断 `if len == 0` 直接返回空切片或使用 `NonNull::dangling()`。
2. **`CString::new(...).unwrap().as_ptr()` 悬垂指针灾难**：临时 `CString` 在分号处立刻被 `Drop` 释放，拿到的 `ptr` 马上变成悬垂指针！务必先 `let c_str = CString::new(...)?;`，再用 `c_str.as_ptr()`。
3. **在同一份内存上同时制造两个活跃的 `&mut T`**：哪怕你没写入，只要两个 `&mut` 指向重叠区域同时存在就已经构成 UB（LLVM 的 `noalias` 假设会破坏优化）。
4. **Rust 2024 旧写法报错**：直接写 `#[no_mangle]` 或 `extern "C" { ... }` 在 `edition = "2024"` 下会直接编译失败，需改用 `#[unsafe(no_mangle)]` 与 `unsafe extern "C" { ... }`。

---

## 动手体验示例

```bash
cargo run --manifest-path curriculum/23-unsafe-ffi/examples/Cargo.toml
```

体验裸指针 `&raw mut`、Rust 2024 `unsafe_op_in_unsafe_fn`、手写安全封装 `split_at_mut_custom`，以及通过 `unsafe extern "C"` 调用系统 libc 函数与导出 `#[unsafe(no_mangle)]` C ABI 函数。

## 延伸参考

- [The Rustonomicon（死灵书，Unsafe Rust 权威指南）](https://doc.rust-lang.org/nomicon/)
- [The Rust Edition Guide - Rust 2024 Unsafe Changes](https://doc.rust-lang.org/edition-guide/rust-2024/index.html)
- [Miri：检测 Rust Unsafe 未定义行为的解释器（`cargo +nightly miri test`）](https://github.com/rust-lang/miri)
