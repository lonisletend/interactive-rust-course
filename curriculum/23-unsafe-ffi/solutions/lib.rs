//! 第 23 课参考实现：Unsafe Rust、安全抽象封装与 Rust 2024 FFI

use std::ffi::{CStr, CString, c_char};
use std::mem::MaybeUninit;
use std::ptr;
use std::slice;

pub fn split_at_mut_safe<T>(slice: &mut [T], mid: usize) -> Option<(&mut [T], &mut [T])> {
    let len = slice.len();
    if mid > len {
        return None;
    }
    let ptr = slice.as_mut_ptr();

    // SAFETY:
    // 1. 已验证 `mid <= len`；
    // 2. `ptr` 源自合法切片 `slice`，即使 `len == 0` 也是非空且正确对齐的；
    // 3. `[0..mid)` 与 `[mid..len)` 内存区间完全不相交，满足 `&mut` 独占别名规则；
    // 4. 返回切片的生命周期绑定于输入 `slice`。
    unsafe {
        Some((
            slice::from_raw_parts_mut(ptr, mid),
            slice::from_raw_parts_mut(ptr.add(mid), len - mid),
        ))
    }
}

/// 交换 `a` 和 `b` 指向的值（允许 `a == b`）。
///
/// # Safety
/// - `a` 和 `b` 必须非空、正确对齐，且指向已初始化、可读写访问的 `T` 值；
/// - 调用期间不得存在与 `a`/`b` 冲突的活跃借用。
pub unsafe fn swap_raw<T>(a: *mut T, b: *mut T) {
    // SAFETY: 调用方已担保 `a` 与 `b` 有效、对齐且可读写；`ptr::swap` 明确允许两者重叠（含相等）。
    unsafe {
        ptr::swap(a, b);
    }
}

pub fn swap_indices<T>(slice: &mut [T], i: usize, j: usize) -> bool {
    let len = slice.len();
    if i >= len || j >= len {
        return false;
    }
    let base = slice.as_mut_ptr();

    // SAFETY: `i < len` 且 `j < len`，两个偏移地址都在 `slice` 分配范围内且对齐；
    // 通过单个 `as_mut_ptr()` 派生，不产生重叠 `&mut` 引用，`swap_raw` 安全支持 `i == j`。
    unsafe {
        swap_raw(base.add(i), base.add(j));
    }
    true
}

/// 供 C 调用的 ASCII 数字计数函数。
///
/// # Safety
/// - 若 `ptr` 非空，它必须指向一个有效的以 `'\0'` 结尾的 C 字符串，且内存在本次调用期间保持可读有效。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn c_count_ascii_digits(ptr: *const c_char) -> isize {
    if ptr.is_null() {
        return -1;
    }

    // SAFETY: 已检查 `ptr` 非空，调用方保证其指向合法以 `'\0'` 结尾的 C 字符串。
    let bytes = unsafe { CStr::from_ptr(ptr) }.to_bytes();
    let count = bytes.iter().filter(|b| b.is_ascii_digit()).count();
    isize::try_from(count).unwrap_or(isize::MAX)
}

pub fn count_digits_via_ffi(input: &str) -> Option<usize> {
    let c_str = CString::new(input).ok()?;
    // SAFETY: `c_str` 保证以 `'\0'` 结尾，且在调用结束前一直存活。
    let count = unsafe { c_count_ascii_digits(c_str.as_ptr()) };
    usize::try_from(count).ok()
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CStats {
    pub len: usize,
    pub sum: i64,
}

/// 供 C 调用的数组统计函数。
///
/// # Safety
/// - 若 `out` 非空，必须对齐且指向可写的 `CStats` 内存；
/// - 若 `len > 0` 且 `data` 非空，`data` 必须对齐且指向至少 `len` 个连续已初始化的 `i32`。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn c_compute_stats(
    data: *const i32,
    len: usize,
    out: *mut CStats,
) -> bool {
    if out.is_null() {
        return false;
    }

    if len == 0 {
        // SAFETY: 已验证 `out` 非空，调用方担保其对齐且可写。
        unsafe {
            ptr::write(out, CStats { len: 0, sum: 0 });
        }
        return true;
    }

    if data.is_null() {
        return false;
    }

    // SAFETY: 已验证 `len > 0` 且 `data` 非空，调用方担保 `data` 指向 `len` 个有效连续 `i32`。
    let values = unsafe { slice::from_raw_parts(data, len) };
    let sum = values
        .iter()
        .fold(0_i64, |acc, &x| acc.wrapping_add(i64::from(x)));

    // SAFETY: 已验证 `out` 非空，调用方担保其对齐且可写。
    unsafe {
        ptr::write(out, CStats { len, sum });
    }
    true
}

pub fn compute_stats_safe(data: &[i32]) -> CStats {
    let mut out = MaybeUninit::<CStats>::uninit();
    // SAFETY: `data.as_ptr()` 对 `data.len()` 个元素有效，`out.as_mut_ptr()` 指向对齐的可写内存。
    let ok = unsafe { c_compute_stats(data.as_ptr(), data.len(), out.as_mut_ptr()) };
    debug_assert!(ok);
    // SAFETY: `c_compute_stats` 返回 `true` 保证已通过 `ptr::write` 初始化 `out`。
    unsafe { out.assume_init() }
}
