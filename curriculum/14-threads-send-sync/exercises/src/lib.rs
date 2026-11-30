//! 第 14 课练习：多线程基础、作用域线程（thread::scope）与 Send/Sync 约束
//!
//! 请实现以下 4 个任务，完成后运行 `verify_exercise.sh 14` 验证。

use std::thread;

/// 任务 1：使用 `std::thread::scope` 对切片并行求和（零拷贝，不要克隆 `data`）
///
/// 边界要求：
/// - 若 `data.is_empty()`，直接返回 `0`。
/// - `num_threads` 应被规范化到 `1..=data.len()` 区间内（避免 `num_threads == 0` 除零或启动多余空线程）。
/// - 使用 `data.chunks(...)` 将数据切分给多个作用域线程并行求和，再汇总返回。
pub fn parallel_sum(data: &[i64], num_threads: usize) -> i64 {
    let _ = (data, num_threads, thread::available_parallelism);
    todo!("使用 thread::scope 与 chunks 实现零拷贝并行求和")
}

/// 任务 2：使用 `std::thread::scope` 与 `chunks_mut` 实现无锁并行原地变换
///
/// 请留意函数签名中的 Trait Bound：
/// - `T: Send`：允许将互不重叠的可变切片 `&mut [T]` 发送给不同工作线程。
/// - `F: Fn(&mut T) + Sync`：允许多个工作线程并发共享不可变引用 `&F`。
///
/// 边界要求：
/// - 若 `data.is_empty()`，直接返回。
/// - `num_threads` 应规范化到 `1..=data.len()`。
pub fn parallel_map_in_place<T, F>(data: &mut [T], num_threads: usize, f: F)
where
    T: Send,
    F: Fn(&mut T) + Sync,
{
    let _ = (data, num_threads, f);
    todo!("使用 thread::scope 与 chunks_mut 并行原地调用 f")
}

/// 任务 3 的汇总报告
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskReport {
    /// 按任务输入顺序收集的所有正常返回值
    pub succeeded: Vec<i32>,
    /// 发生 panic 的任务数量
    pub panicked: usize,
}

/// 任务 3：使用 `std::thread::spawn` 在独立线程中隔离执行一批任务
///
/// 要求：
/// - 为 `tasks` 中的每个闭包启动一个独立线程执行。
/// - 按原始 `tasks` 顺序依次 `join()`：
///   - `Ok(val)` -> 追加到 `TaskReport::succeeded`
///   - `Err(_)`（子线程 panic） -> `TaskReport::panicked += 1`
pub fn run_isolated_tasks<F>(tasks: Vec<F>) -> TaskReport
where
    F: FnOnce() -> i32 + Send + 'static,
{
    let _ = tasks;
    todo!("用 thread::spawn 并行执行任务并隔离统计成功值与 panic 数")
}

/// 任务 4：使用 `std::thread::scope` 并行统计包含子串 `needle` 的行数
///
/// 边界要求：
/// - 若 `lines.is_empty()`，返回 `0`。
/// - `num_threads` 规范化到 `1..=lines.len()`。
/// - 直接借用 `lines` 与 `needle`，不产生字符串克隆。
pub fn parallel_count_matching(lines: &[&str], needle: &str, num_threads: usize) -> usize {
    let _ = (lines, needle, num_threads);
    todo!("使用 thread::scope 并行统计包含 needle 的行数")
}
