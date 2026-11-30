//! 第 20 课里程碑实战：异步并发 TCP 代理服务
//!
//! 请实现一个支持并发限流、双向转发、原子指标统计与优雅退出的异步 TCP 代理，
//! 完成后运行 `verify_exercise.sh 20` 验证。

use std::io;
use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::time::Duration;

use tokio::net::TcpListener;
use tokio::sync::watch;
use tokio::task::JoinHandle;

/// 代理配置
#[derive(Debug, Clone)]
pub struct ProxyConfig {
    /// 上游目标服务地址
    pub upstream_addr: SocketAddr,
    /// 最大允许同时活跃的代理连接数（至少为 1）
    pub max_connections: usize,
    /// 连接上游的超时时间
    pub connect_timeout: Duration,
}

/// 不可变指标快照（便于观测与断言）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MetricsSnapshot {
    pub total_accepted: usize,
    pub active_connections: usize,
    pub rejected_connections: usize,
    pub bytes_to_upstream: u64,
    pub bytes_to_client: u64,
}

/// 线程安全的无锁实时指标容器
#[derive(Debug, Default)]
pub struct ProxyMetrics {
    pub total_accepted: AtomicUsize,
    pub active_connections: AtomicUsize,
    pub rejected_connections: AtomicUsize,
    pub bytes_to_upstream: AtomicU64,
    pub bytes_to_client: AtomicU64,
}

impl ProxyMetrics {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn snapshot(&self) -> MetricsSnapshot {
        MetricsSnapshot {
            total_accepted: self.total_accepted.load(Ordering::Relaxed),
            active_connections: self.active_connections.load(Ordering::Relaxed),
            rejected_connections: self.rejected_connections.load(Ordering::Relaxed),
            bytes_to_upstream: self.bytes_to_upstream.load(Ordering::Relaxed),
            bytes_to_client: self.bytes_to_client.load(Ordering::Relaxed),
        }
    }
}

/// 运行中的代理服务控制句柄
pub struct ProxyHandle {
    local_addr: SocketAddr,
    metrics: Arc<ProxyMetrics>,
    shutdown_tx: watch::Sender<bool>,
    server_task: JoinHandle<io::Result<()>>,
}

impl ProxyHandle {
    /// 返回代理实际绑定的本地监听地址（支持 `127.0.0.1:0` 动态端口）
    pub fn local_addr(&self) -> SocketAddr {
        self.local_addr
    }

    /// 返回共享指标句柄，可在代理运行期间实时观测连接状态
    pub fn metrics(&self) -> Arc<ProxyMetrics> {
        Arc::clone(&self.metrics)
    }

    /// 触发优雅关闭：停止接收新连接、通知并等待全部活跃转发任务结束，返回最终指标快照。
    pub async fn shutdown(self) -> io::Result<MetricsSnapshot> {
        let _ = (self.shutdown_tx, self.server_task, self.metrics);
        todo!("通过 watch 发送关闭信号、等待 server_task 结束并返回最终 MetricsSnapshot")
    }
}

/// 启动异步并发 TCP 代理服务
///
/// 核心需求：
/// 1. 使用 `Arc<tokio::sync::Semaphore>::new(config.max_connections.max(1))` 限制最大并发连接数。
/// 2. 主循环使用 `tokio::select!` 同时处理：
///    - `listener.accept()` 接入新连接；
///    - `tasks.join_next()`（当 `JoinSet` 非空时回收已完成任务）；
///    - `shutdown_rx.changed()` 停机信号（循环开头务必检查 `*shutdown_rx.borrow()`）。
/// 3. 接入新连接后，**先**调用 `semaphore.clone().try_acquire_owned()`：
///    - 若名额已满（`Err`）：`metrics.rejected_connections` 加 1，立即丢弃 `inbound` 关闭连接。
///    - 若获取成功（`Ok(permit)`）：`metrics.total_accepted` 加 1，构造 RAII 守卫递增
///      `active_connections`（并在 `Drop` 时自动递减并释放 `permit`），随后向 `JoinSet` 派生连接任务。
/// 4. 每个连接任务内部：
///    - 在 `config.connect_timeout` 限时内连接 `config.upstream_addr`（失败/超时则安静返回，由守卫清理计数）；
///    - 使用 `tokio::select!` 同时运行 `tokio::io::copy_bidirectional(&mut inbound, &mut outbound)`
///      与 `conn_shutdown.changed()`；
///    - 若 `copy_bidirectional` 返回 `Ok((to_up, to_client))`，分别原子累加至
///      `bytes_to_upstream` 与 `bytes_to_client`。
/// 5. 收到关闭信号退出主循环后，等待 `JoinSet` 中全部活跃连接任务收尾完毕再退出。
pub async fn start_proxy(listener: TcpListener, config: ProxyConfig) -> io::Result<ProxyHandle> {
    let _ = (listener, config);
    todo!("实现异步并发 TCP 代理服务")
}
