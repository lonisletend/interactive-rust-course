# 第 23 课真实项目源码精读指南

## 检索目标（用于关联的本地 Rust 仓库）

在关联仓库中寻找高质量的 `unsafe` 封装与 FFI 边界代码，重点审视它们的 `// SAFETY:` 论证质量：
1. 带有 `# Safety` 文档与 `// SAFETY:` 注释的安全抽象模块。
2. `unsafe extern "C"` / `#[repr(C)]` / `CStr` / `CString` 的跨语言桥接代码。
3. 观察项目如何在极小的私有模块内收敛 `unsafe`，对外只暴露 100% Safe 接口。

## 推荐 `rg` 检索模式

```bash
rg -n "// SAFETY:" --type rust
rg -n "unsafe extern" --type rust
rg -n "#\[repr\(C\)\]" --type rust
rg -n "from_raw_parts" --type rust
```

## 黑盒降噪提示

- 阅读含 `unsafe` 的源码时，切忌只看语法本身，而要像安全审计员一样对照问三个问题：**“指针是否非空且对齐？”、“内存是否已初始化且活得够久？”、“是否违背 `&mut` 独占别名规则？”**
- 若看到 `MaybeUninit<T>`，把它理解为“尚未初始化但已分配好对齐槽位的原始内存”，必须先写入再 `assume_init()`。

## 兜底赏析片段（未关联仓库或无匹配时使用）

**来源：Rust 标准库核心设计范式 — `std::slice::split_at_mut` 与安全边界收敛**

```rust
use std::slice;

/// 对外 100% Safe，但内部必须借助 unsafe 才能向借用检查器证明两半互不重叠
pub fn split_at_mut_checked<T>(values: &mut [T], mid: usize) -> Option<(&mut [T], &mut [T])> {
    let len = values.len();
    if mid > len {
        return None;
    }

    let ptr = values.as_mut_ptr();
    // SAFETY:
    // - `mid <= len` 已校验，不会越界；
    // - `ptr` 源自合法切片，保证非空且对齐；
    // - `[0..mid)` 与 `[mid..len)` 区间严格不相交，不存在可变别名冲突；
    // - 两个返回切片的生命周期都受输入 `values` 约束，不会悬垂。
    unsafe {
        Some((
            slice::from_raw_parts_mut(ptr, mid),
            slice::from_raw_parts_mut(ptr.add(mid), len - mid),
        ))
    }
}
```

**解读要点**：
- 这是全 Rust 生态最经典的安全抽象案例：安全代码无法让编译器同时借出同一切片的两段 `&mut`（借用检查器只看到整个切片被借用），于是用仅 6 行 `unsafe` 配合严格的 `mid <= len` 前置检查，把底层能力封装成了调用方**不可能用错**的 Safe API。
- 注意 `// SAFETY:` 注释不是敷衍地写“这里安全”，而是逐条列出每一项被满足的不变量。
