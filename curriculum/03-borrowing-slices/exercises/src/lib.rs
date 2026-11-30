//! 第 03 课练习：借用、引用、NLL 与切片
//!
//! 请实现以下 4 个函数，完成后运行 `verify_exercise.sh 03` 验证。

/// 任务 1：原地归一化切片中的每个元素，将超过 `max_val` 的值截断为 `max_val`，
/// 并返回本次被修改（截断）的元素个数。
pub fn clamp_in_place(nums: &mut [i32], max_val: i32) -> usize {
    let _ = (nums, max_val);
    todo!("原地截断大于 max_val 的元素并返回修改计数")
}

/// 任务 2：零拷贝提取键值对（形如 `"key = value"`）。
/// 找到第一个 `'='`，将其左右两边做 `.trim()` 后以 `Some((key, value))` 返回。
/// 要求：
/// - 若不含 `'='` 或 key 为空，返回 `None`。
/// - 返回的 `&str` 直接借用自输入 `line`，不产生任何 `String` 堆分配。
pub fn split_key_value(line: &str) -> Option<(&str, &str)> {
    let _ = line;
    todo!("零拷贝拆分 key = value")
}

/// 任务 3：使用切片可变借用原地反转整个切片（请勿分配新 Vec，也不要直接调用 `.reverse()`，
/// 试着用双指针 + `slice.swap(l, r)` 或 `split_at_mut` 亲手实现一次）。
pub fn reverse_in_place<T>(slice: &mut [T]) {
    let _ = slice;
    todo!("原地反转切片")
}

/// 任务 4：返回切片中最大的连续正数子切片的长度（严格大于 0）。
/// 例如 `&[1, 2, 0, 3, 4, 5, -1, 2]` -> `3`（对应 `&[3, 4, 5]`）。
pub fn longest_positive_run(nums: &[i32]) -> usize {
    let _ = nums;
    todo!("计算最长连续正数子切片长度")
}
