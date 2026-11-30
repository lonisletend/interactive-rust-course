//! 第 11 课练习：闭包（Fn/FnMut/FnOnce）、自定义 Iterator 与惰性适配器链
//!
//! 请实现以下 4 个任务，完成后运行 `verify_exercise.sh 11` 验证。

/// 任务 1：自定义等差步进迭代器 `[start, end)`（左闭右开）
#[derive(Debug, Clone)]
pub struct RangeStep {
    current: i64,
    end: i64,
    step: i64,
    done: bool,
}

impl RangeStep {
    /// 构造 `[start, end)`、步长为 `step` 的迭代器：
    /// - 若 `step <= 0`，返回 `None`；
    /// - 否则返回 `Some(RangeStep { ... })`（若 `start >= end`，首次 `next()` 直接返回 `None`）。
    pub fn new(start: i64, end: i64, step: i64) -> Option<Self> {
        let _ = (start, end, step);
        todo!("校验 step > 0 并构造 RangeStep")
    }
}

impl Iterator for RangeStep {
    type Item = i64;

    /// 每次产出当前值 `current`，然后推进 `current + step`：
    /// - 若 `done` 或 `current >= end`，返回 `None`；
    /// - 注意使用 `checked_add` 防止接近 `i64::MAX` 时加法溢出（溢出时标记 `done = true`）。
    fn next(&mut self) -> Option<Self::Item> {
        todo!("安全推进 RangeStep 并产出下一元素")
    }
}

/// 任务 2A：`FnMut` 高阶函数
///
/// 对 `items` 中的每个元素调用 `f(index, item)`（`index` 从 0 开始）并收集为 `Vec<U>`。
pub fn apply_with_index<T, U, F>(items: &[T], mut f: F) -> Vec<U>
where
    F: FnMut(usize, &T) -> U,
{
    let _ = (items, &mut f);
    todo!("遍历 items 并调用 FnMut 闭包 f(index, item)")
}

/// 任务 2B：`FnOnce` 高阶函数
///
/// 执行一次 `f()`，返回 `(format!("[done] {label}"), result)`。
pub fn run_once_and_tag<F, R>(label: &str, f: F) -> (String, R)
where
    F: FnOnce() -> R,
{
    let _ = (label, f);
    todo!("调用一次 FnOnce 闭包并附带标签返回")
}

/// 任务 3：纯迭代器流水线（零中间 Vec 分配）
///
/// 从 `nums` 中筛选出偶数（`n % 2 == 0`），最多取前 `limit` 个，返回它们的平方和。
pub fn sum_even_squares(nums: &[i64], limit: usize) -> i64 {
    let _ = (nums, limit);
    todo!("使用 filter / take / map / sum 惰性链计算前 limit 个偶数的平方和")
}

/// 任务 4：`filter_map` + `collect::<Result<Vec<u32>, String>>()` 短路解析
///
/// 规则：
/// - 按逗号 `','` 切分 `input`，对每段做 `trim()`，忽略空片段；
/// - 将每个非空片段解析为 `i32`：
///   - 解析失败返回 `Err(format!("invalid number: {token}"))`；
///   - 若解析值 `<= 0` 返回 `Err(format!("non-positive number: {n}"))`；
///   - 否则转为 `u32`；
/// - 利用 `collect::<Result<Vec<u32>, String>>()` 收集结果（遇首个错误立即短路）。
pub fn parse_positive_csv(input: &str) -> Result<Vec<u32>, String> {
    let _ = input;
    todo!("用迭代器链与 collect::<Result<Vec<u32>, String>>() 解析正整数 CSV")
}
