//! 第 07 课练习：Vec、HashMap Entry API、UTF-8 安全切片与 PathBuf
//!
//! 请实现以下 4 个函数，完成后运行 `verify_exercise.sh 07` 验证。

use std::collections::HashMap;
use std::path::PathBuf;

/// 任务 1：统计文本词频（使用 `HashMap::entry` API）
///
/// 规则：
/// - 按空白字符（`split_whitespace`）切分单词；
/// - 去除每个词首尾常见标点（`.,!?;:"'()`）；
/// - 统一转为小写（`to_lowercase`）；
/// - 若清洗后为空字符串，则忽略；
/// - 返回 `HashMap<String, usize>`，记录每个规范化单词出现的次数。
pub fn word_frequency(text: &str) -> HashMap<String, usize> {
    let _ = text;
    todo!("使用 HashMap::entry 统计清洗后的词频")
}

/// 任务 2：UTF-8 安全的按字符数截断（零堆分配）
///
/// 规则：
/// - 最多保留前 `max_chars` 个 Unicode 标量值（`char`）；
/// - 绝不能在多字节 UTF-8 字符（如中文、Emoji）中间切片导致 panic；
/// - 若 `s` 的字符总数不超过 `max_chars`，返回完整的 `s`；
/// - 直接返回借用自 `s` 的 `&str`，不要分配新的 `String`。
pub fn safe_truncate(s: &str, max_chars: usize) -> &str {
    let _ = (s, max_chars);
    todo!("使用 char_indices 实现安全且零分配的 UTF-8 截断")
}

/// 任务 3：按文件扩展名对路径列表分组
///
/// 规则：
/// - 使用 `Path::extension()` 提取扩展名；
/// - 若存在合法 UTF-8 扩展名，将其转为小写作为 key（如 `"RS"` -> `"rs"`）；
/// - 若没有扩展名或扩展名不是合法 UTF-8，统一归入 `"<none>"`；
/// - 保持同一分组内路径的原始出现顺序。
pub fn group_by_extension(paths: &[PathBuf]) -> HashMap<String, Vec<PathBuf>> {
    let _ = paths;
    todo!("使用 Path::extension 与 HashMap::entry 对路径分组")
}

/// 任务 4：合并两个已升序排列的切片并去重
///
/// 规则：
/// - 输入 `a` 和 `b` 均已按升序排列（各自内部可能包含重复元素）；
/// - 返回一个新的升序且无重复元素的 `Vec<i32>`；
/// - 建议用双指针合并并配合 `Vec::with_capacity` 减少扩容。
pub fn merge_sorted_dedup(a: &[i32], b: &[i32]) -> Vec<i32> {
    let _ = (a, b);
    todo!("合并两个有序切片并去重")
}
