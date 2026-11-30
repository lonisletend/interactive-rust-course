use std::ptr;

use lesson23_exercises::{
    CStats, c_compute_stats, c_count_ascii_digits, compute_stats_safe, count_digits_via_ffi,
    split_at_mut_safe, swap_indices, swap_raw,
};

#[test]
fn test_split_at_mut_safe() {
    let mut nums = [1, 2, 3, 4, 5];
    let (l, r) = split_at_mut_safe(&mut nums, 2).expect("mid=2 合法");
    l[0] = 10;
    r[2] = 50;
    assert_eq!(nums, [10, 2, 3, 4, 50]);

    let (l0, r0) = split_at_mut_safe(&mut nums, 0).expect("mid=0 合法");
    assert!(l0.is_empty());
    assert_eq!(r0.len(), 5);

    let (le, re) = split_at_mut_safe(&mut nums, 5).expect("mid=len 合法");
    assert_eq!(le.len(), 5);
    assert!(re.is_empty());

    assert!(split_at_mut_safe(&mut nums, 6).is_none());

    let mut empty: [i32; 0] = [];
    let (el, er) = split_at_mut_safe(&mut empty, 0).expect("空切片 mid=0 合法");
    assert!(el.is_empty() && er.is_empty());
    assert!(split_at_mut_safe(&mut empty, 1).is_none());
}

#[test]
fn test_swap_raw_and_indices() {
    let mut a = String::from("alpha");
    let mut b = String::from("beta");
    // SAFETY: a 与 b 为当前栈上有效的独立局部变量。
    unsafe {
        swap_raw(&raw mut a, &raw mut b);
    }
    assert_eq!(a, "beta");
    assert_eq!(b, "alpha");

    // 指针相等时也必须安全
    // SAFETY: &raw mut a 指向有效局部变量，swap_raw 允许重叠指针。
    unsafe {
        swap_raw(&raw mut a, &raw mut a);
    }
    assert_eq!(a, "beta");

    let mut arr = [10, 20, 30, 40];
    assert!(swap_indices(&mut arr, 1, 3));
    assert_eq!(arr, [10, 40, 30, 20]);
    assert!(swap_indices(&mut arr, 2, 2));
    assert_eq!(arr, [10, 40, 30, 20]);
    assert!(!swap_indices(&mut arr, 0, 4));
    assert!(!swap_indices(&mut arr, 9, 1));
}

#[test]
fn test_c_string_ffi() {
    // SAFETY: c_count_ascii_digits 明确约定接受空指针并返回 -1。
    let null_res = unsafe { c_count_ascii_digits(ptr::null()) };
    assert_eq!(null_res, -1);

    assert_eq!(count_digits_via_ffi("rust-2024-edition-v1"), Some(5));
    assert_eq!(count_digits_via_ffi("no digits here"), Some(0));
    assert_eq!(count_digits_via_ffi(""), Some(0));
    // 含有内部 NUL 字节的字符串无法直接转为 C 字符串
    assert_eq!(count_digits_via_ffi("abc\x00123"), None);

    // 包含非 UTF-8 字节的以 '\0' 结尾原始 C 缓冲区也能安全统计而不 panic
    let raw_non_utf8: [u8; 6] = [0xFF, b'7', 0xFE, b'8', b'9', 0];
    // SAFETY: raw_non_utf8 以 0 结尾且在栈上有效。
    let count = unsafe { c_count_ascii_digits(raw_non_utf8.as_ptr().cast()) };
    assert_eq!(count, 3);
}

#[test]
fn test_c_compute_stats_ffi() {
    let mut out = CStats { len: 99, sum: 99 };

    // out 为空指针返回 false
    // SAFETY: c_compute_stats 约定检查 out.is_null()。
    assert!(!unsafe { c_compute_stats(ptr::null(), 0, ptr::null_mut()) });

    // len == 0 且 data 为空指针：必须安全成功且不得触发 from_raw_parts UB！
    // SAFETY: out 指向有效可写 CStats，len == 0 时不读取 data。
    assert!(unsafe { c_compute_stats(ptr::null(), 0, &raw mut out) });
    assert_eq!(out, CStats { len: 0, sum: 0 });

    // len > 0 且 data 为空指针：必须返回 false
    // SAFETY: out 有效，函数应先检查 data.is_null()。
    assert!(!unsafe { c_compute_stats(ptr::null(), 3, &raw mut out) });

    // Safe 包装正常求和（含可能超出 i32 范围的累加值）
    let big = [i32::MAX, i32::MAX, -10];
    let stats = compute_stats_safe(&big);
    assert_eq!(
        stats,
        CStats {
            len: 3,
            sum: i64::from(i32::MAX) * 2 - 10,
        }
    );
    assert_eq!(compute_stats_safe(&[]), CStats { len: 0, sum: 0 });
}
