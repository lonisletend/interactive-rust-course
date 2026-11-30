//! 第 18 课练习：Tokio 运行时、并发编排、阻塞卸载与竞态取消
//!
//! 请实现以下 4 个异步函数，完成后运行 `verify_exercise.sh 18` 验证。

use std::future::Future;
use std::time::Duration;

/// 任务 1：使用 `tokio::join!` 并发驱动两个 Future 并返回结果元组
///
/// 注意：不要依次 `.await`（那会变成串行），必须并发执行！
pub async fn run_both_concurrently<F1, F2, A, B>(f1: F1, f2: F2) -> (A, B)
where
    F1: Future<Output = A>,
    F2: Future<Output = B>,
{
    let _ = (f1, f2);
    todo!("使用 tokio::join! 并发执行 f1 与 f2")
}

/// 任务 2：超时兜底执行
///
/// 使用 `tokio::time::timeout` 在 `limit` 时间内等待 `fut` 完成：
/// - 若在时限内完成，返回 `fut` 的输出；
/// - 若超时，取消 `fut` 并返回 `fallback`。
pub async fn with_timeout_fallback<F, T>(limit: Duration, fut: F, fallback: T) -> T
where
    F: Future<Output = T>,
{
    let _ = (limit, fut, fallback);
    todo!("使用 tokio::time::timeout 实现超时兜底")
}

/// 任务 3：将 CPU 密集型计算卸载到 `tokio::task::spawn_blocking`
///
/// 给定一组整数 `nums`，并发（通过 `spawn_blocking`）计算每个数 `n` 的平方 `n.saturating_mul(n)`，
/// 并**严格保持输入顺序**返回结果向量。
pub async fn parallel_squares_blocking(nums: Vec<u64>) -> Vec<u64> {
    let _ = nums;
    todo!("使用 tokio::task::spawn_blocking 并发计算平方并保持原顺序")
}

/// 任务 4：双路竞态容错（First-Ok Racing）
///
/// 并发运行 `f1` 和 `f2`（均返回 `Result<T, E>`）：
/// - 只要**先完成**的一方返回 `Ok(v)`，立即返回 `Ok(v)`（自动取消另一方）；
/// - 如果先完成的一方返回 `Err(e)`，**不要立刻放弃**，继续等待另一方：
///   - 若另一方返回 `Ok(v)`，返回 `Ok(v)`；
///   - 若两方都失败，返回 `Err((err_of_f1, err_of_f2))`（注意元组顺序固定为 `(f1的错误, f2的错误)`！）。
///
/// 提示：使用 `tokio::pin!(f1, f2)` 配合 `tokio::select!`。
pub async fn race_first_ok<F1, F2, T, E>(f1: F1, f2: F2) -> Result<T, (E, E)>
where
    F1: Future<Output = Result<T, E>>,
    F2: Future<Output = Result<T, E>>,
{
    let _ = (f1, f2);
    todo!("使用 tokio::pin! 和 tokio::select! 实现双路竞态容错")
}
