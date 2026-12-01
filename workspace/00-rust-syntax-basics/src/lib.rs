//! 第 00 课练习：Rust 基础语法速通
//!
//! 覆盖：标量与 Unicode `char`、元组解构、定长数组、Range 循环、`mod`/`pub`/`use` 与 `format!`。
//! 请完成以下 5 个任务，完成后运行 `verify_exercise.sh 00` 验证。

/// 任务 1：标量与 Unicode 字符统计
/// 返回 `(chars_count, bytes_count)`，分别表示字符串 `s` 的 Unicode 字符数与 UTF-8 字节数。
/// 提示：字符串有 `.chars().count()` 与 `.len()`。
pub fn unicode_and_byte_len(s: &str) -> (usize, usize) {
    let _ = s;
    // todo!("返回 (Unicode 字符数, UTF-8 字节数)")
    (s.chars().count(), s.len())
}

/// 任务 2：元组解构与返回
/// 输入矩形宽高 `dims: (u32, u32)`（先解构为 `(width, height)`），
/// 返回 `(area, perimeter, is_square)`：
/// - `area`: 面积 `width * height`
/// - `perimeter`: 周长 `2 * (width + height)`
/// - `is_square`: 当 `width == height && width > 0` 时为 `true`
pub fn rect_stats(dims: (u32, u32)) -> (u32, u32, bool) {
    let _ = dims;
    // todo!("解构元组并计算面积、周长与是否为正方形")
    let (width, height) = dims;
    (width * height, 2*(width + height), if width == height && width > 0 { true } else { false })
}

/// 任务 3：定长数组初始化与前缀和
/// 输入长度为 4 的定长数组 `[i32; 4]`，返回其前缀和数组 `[i32; 4]`。
/// 例如：`[1, 2, 3, 4]` -> `[1, 3, 6, 10]`。
/// 提示：先用 `let mut out = [0; 4];` 初始化结果数组，再结合 `for` 循环累加。
pub fn prefix_sum_4(arr: [i32; 4]) -> [i32; 4] {
    let _ = arr;
    // todo!("计算长度为 4 的定长数组前缀和")
    let mut out = [0; 4];
    let mut sum = 0;
    for i in 0..4 {
        sum += arr[i];
        out[i] = sum;
    }
    out
}

/// 任务 4：闭区间 `..=` 与条件控制流
/// 计算闭区间 `[start, end]` 内所有偶数的总和（若 `start > end`，返回 `0`）。
/// 例如：`sum_inclusive_evens(2, 6)` -> `2 + 4 + 6 = 12`。
pub fn sum_inclusive_evens(start: i32, end: i32) -> i32 {
    let _ = (start, end);
    // todo!("使用 start..=end 计算闭区间内所有偶数之和")
    if start > end {
        return 0;
    }
    let mut sum = 0;
    for n in start..=end {
        if n % 2 == 0 {
            sum += n;
        }
    }
    sum
}

/// 任务 5：模块可见性（`mod` / `pub` / `use`）与 `format!` 宏
/// 1. 在 `pub mod score` 中实现公开函数 `pub fn clamp_percent(raw: i32) -> u8`：
///    将 `raw` 限制在 `0..=100` 区间内并转为 `u8`（小于 0 返回 0，大于 100 返回 100）。
/// 2. 在外层 `format_badge` 中调用 `score::clamp_percent` 并使用 `format!` 返回
///    形如 `"[Alice] 85%"` 的字符串。
pub mod score {
    pub fn clamp_percent(raw: i32) -> u8 {
        let _ = raw;
        // todo!("将原始分数截断到 0..=100 并返回 u8")
        if raw < 0 { 0 } else if raw > 100 { 100 } else {
            let mut num: u8 = 0;
            for _i in 1..=raw {
                num += 1;
            }
            num
        }
    }
}

pub fn format_badge(name: &str, raw_score: i32) -> String {
    let _ = (name, raw_score);
    // todo!("调用 score::clamp_percent 并用 format! 格式化为 \"[name] xx%\"")
    format!("[{name}] {}%", score::clamp_percent(raw_score))
}
