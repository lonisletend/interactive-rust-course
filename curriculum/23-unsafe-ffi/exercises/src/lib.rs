//! 第 23 课练习：Unsafe Rust、安全抽象封装与 Rust 2024 FFI
//!
//! 请实现以下任务，务必遵循 Rust 2024 规范：
//! - 在 `unsafe fn` 内部显式使用 `unsafe { ... }` 块；
//! - 为每个 `unsafe` 块写清 `// SAFETY:` 注释；
//! - 为导出的 C ABI 函数标注 `#[unsafe(no_mangle)]` 并严格校验空指针与边界条件。
//! 完成后运行 `verify_exercise.sh 23` 验证。

use std::ffi::c_char;

/// 任务 1：安全抽象封装 —— 手写 `split_at_mut_safe`
///
/// 使用裸指针（`as_mut_ptr`、`add`）与 `std::slice::from_raw_parts_mut` 将可变切片在 `mid` 处拆分为两个不重叠的可变切片：
/// - 若 `mid > slice.len()`，返回 `None`（不得 panic 或触发 UB）；
/// - 若 `mid <= slice.len()`，返回 `Some((left, right))`；
/// - 必须正确处理 `mid == 0`、`mid == slice.len()` 与空切片。
/// （提示：请不要直接偷懒调用标准库的 `slice.split_at_mut`，亲手练习用 `unsafe` 构造安全抽象！）
pub fn split_at_mut_safe<T>(slice: &mut [T], mid: usize) -> Option<(&mut [T], &mut [T])> {
    let _ = (slice, mid);
    todo!("使用裸指针与 from_raw_parts_mut 实现安全切分，并写明 SAFETY 注释")
}

/// 任务 2a：Rust 2024 `unsafe fn`（显式内部 `unsafe` 块）
///
/// 交换 `a` 和 `b` 指向的值（即使 `a == b` 也必须安全无 UB，推荐使用 `std::ptr::swap`）。
///
/// # Safety
/// - `a` 和 `b` 必须非空、正确对齐，且指向已初始化、可读写访问的 `T` 值；
/// - 调用期间不得存在与 `a`/`b` 冲突的活跃借用。
pub unsafe fn swap_raw<T>(a: *mut T, b: *mut T) {
    let _ = (a, b);
    todo!("在 unsafe fn 内显式包裹 unsafe 块调用 ptr::swap")
}

/// 任务 2b：基于 `swap_raw` 封装 100% Safe 的切片元素交换函数
///
/// - 若 `i >= slice.len()` 或 `j >= slice.len()`，返回 `false`；
/// - 若 `i == j` 且在界内，安全保持不变并返回 `true`；
/// - 否则通过 `swap_raw` 交换 `slice[i]` 与 `slice[j]` 并返回 `true`。
pub fn swap_indices<T>(slice: &mut [T], i: usize, j: usize) -> bool {
    let _ = (slice, i, j);
    todo!("校验边界后通过裸指针调用 swap_raw")
}

/// 任务 3a：导出给 C 调用的 ASCII 数字计数函数（Rust 2024 `#[unsafe(no_mangle)]`）
///
/// - 若 `ptr` 为空指针，安全返回 `-1`；
/// - 否则将其视为以 `'\0'` 结尾的 C 字符串，按字节统计 `'0'..='9'` 的个数并返回（`isize`）；
/// - 切勿假设字符串一定是合法 UTF-8，应基于 `CStr::from_ptr(ptr).to_bytes()` 统计，避免任何 panic。
///
/// # Safety
/// - 若 `ptr` 非空，它必须指向一个有效的以 `'\0'` 结尾的 C 字符串，且内存有效期覆盖本次调用。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn c_count_ascii_digits(ptr: *const c_char) -> isize {
    let _ = ptr;
    // TODO: 校验空指针并使用 CStr::from_ptr 安全统计 ASCII 数字个数
    // （注意：extern "C" 函数中避免触发 panic/todo!()，否则会直接 abort 整个进程）
    -2
}

/// 任务 3b：为 `c_count_ascii_digits` 提供 Safe Rust 包装
///
/// - 使用 `CString::new(input)` 构造 C 字符串；
/// - 若 `input` 内部包含 NUL 字节（`'\0'`），返回 `None`；
/// - 否则调用 `c_count_ascii_digits` 并返回 `Some(count)`。
pub fn count_digits_via_ffi(input: &str) -> Option<usize> {
    let _ = input;
    todo!("使用 CString 安全封装对 c_count_ascii_digits 的调用")
}

/// 任务 4：`#[repr(C)]` FFI 统计结构体与安全边界防护
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CStats {
    pub len: usize,
    pub sum: i64,
}

/// 供 C 调用的数组统计函数：
/// - 若 `out` 为空指针，直接返回 `false`；
/// - 若 `len == 0`，无论 `data` 是否为空指针，都向 `*out` 写入 `CStats { len: 0, sum: 0 }` 并返回 `true`
///   （重要：绝不要把空指针传给 `slice::from_raw_parts(data, 0)`，那会触发 UB！）；
/// - 若 `len > 0 && data.is_null()`，返回 `false`；
/// - 否则读取 `len` 个 `i32` 累加为 `i64`（使用 `wrapping_add` 防止溢出 panic），写入 `*out` 并返回 `true`。
///
/// # Safety
/// - 若 `out` 非空，必须对齐且指向可写的 `CStats` 内存（允许未初始化，可用 `ptr::write` 写入）；
/// - 若 `len > 0` 且 `data` 非空，`data` 必须对齐且指向至少 `len` 个连续已初始化的 `i32`。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn c_compute_stats(
    data: *const i32,
    len: usize,
    out: *mut CStats,
) -> bool {
    let _ = (data, len, out);
    // TODO: 安全校验 out / len / data，写入 CStats 并杜绝空指针传入 from_raw_parts
    // （注意：extern "C" 函数中避免触发 panic/todo!()，否则会直接 abort 整个进程）
    false
}

/// 为 `c_compute_stats` 提供 100% Safe 包装
pub fn compute_stats_safe(data: &[i32]) -> CStats {
    let _ = data;
    todo!("调用 c_compute_stats 并返回结果")
}
