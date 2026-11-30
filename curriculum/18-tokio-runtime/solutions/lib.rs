use std::future::Future;
use std::time::Duration;

pub async fn run_both_concurrently<F1, F2, A, B>(f1: F1, f2: F2) -> (A, B)
where
    F1: Future<Output = A>,
    F2: Future<Output = B>,
{
    tokio::join!(f1, f2)
}

pub async fn with_timeout_fallback<F, T>(limit: Duration, fut: F, fallback: T) -> T
where
    F: Future<Output = T>,
{
    tokio::time::timeout(limit, fut).await.unwrap_or(fallback)
}

pub async fn parallel_squares_blocking(nums: Vec<u64>) -> Vec<u64> {
    let mut handles = Vec::with_capacity(nums.len());
    for n in nums {
        handles.push(tokio::task::spawn_blocking(move || n.saturating_mul(n)));
    }

    let mut out = Vec::with_capacity(handles.len());
    for handle in handles {
        out.push(handle.await.expect("blocking task panicked"));
    }
    out
}

pub async fn race_first_ok<F1, F2, T, E>(f1: F1, f2: F2) -> Result<T, (E, E)>
where
    F1: Future<Output = Result<T, E>>,
    F2: Future<Output = Result<T, E>>,
{
    tokio::pin!(f1, f2);

    tokio::select! {
        res1 = &mut f1 => match res1 {
            Ok(v) => Ok(v),
            Err(e1) => match f2.await {
                Ok(v) => Ok(v),
                Err(e2) => Err((e1, e2)),
            },
        },
        res2 = &mut f2 => match res2 {
            Ok(v) => Ok(v),
            Err(e2) => match f1.await {
                Ok(v) => Ok(v),
                Err(e1) => Err((e1, e2)),
            },
        },
    }
}
