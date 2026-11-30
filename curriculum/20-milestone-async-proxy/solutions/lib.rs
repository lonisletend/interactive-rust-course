use std::io;
use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::time::Duration;

use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{OwnedSemaphorePermit, Semaphore, watch};
use tokio::task::{JoinHandle, JoinSet};

#[derive(Debug, Clone)]
pub struct ProxyConfig {
    pub upstream_addr: SocketAddr,
    pub max_connections: usize,
    pub connect_timeout: Duration,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MetricsSnapshot {
    pub total_accepted: usize,
    pub active_connections: usize,
    pub rejected_connections: usize,
    pub bytes_to_upstream: u64,
    pub bytes_to_client: u64,
}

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

struct ActiveConnectionGuard {
    metrics: Arc<ProxyMetrics>,
    _permit: OwnedSemaphorePermit,
}

impl ActiveConnectionGuard {
    fn enter(metrics: Arc<ProxyMetrics>, permit: OwnedSemaphorePermit) -> Self {
        metrics.active_connections.fetch_add(1, Ordering::Relaxed);
        Self {
            metrics,
            _permit: permit,
        }
    }
}

impl Drop for ActiveConnectionGuard {
    fn drop(&mut self) {
        self.metrics
            .active_connections
            .fetch_sub(1, Ordering::Relaxed);
    }
}

pub struct ProxyHandle {
    local_addr: SocketAddr,
    metrics: Arc<ProxyMetrics>,
    shutdown_tx: watch::Sender<bool>,
    server_task: JoinHandle<io::Result<()>>,
}

impl ProxyHandle {
    pub fn local_addr(&self) -> SocketAddr {
        self.local_addr
    }

    pub fn metrics(&self) -> Arc<ProxyMetrics> {
        Arc::clone(&self.metrics)
    }

    pub async fn shutdown(self) -> io::Result<MetricsSnapshot> {
        let _ = self.shutdown_tx.send(true);
        self.server_task
            .await
            .map_err(|err| io::Error::other(format!("proxy server task panicked: {err}")))??;
        Ok(self.metrics.snapshot())
    }
}

async fn forward_connection(
    mut inbound: TcpStream,
    config: ProxyConfig,
    metrics: Arc<ProxyMetrics>,
    mut shutdown: watch::Receiver<bool>,
    guard: ActiveConnectionGuard,
) {
    let _guard = guard;

    if *shutdown.borrow() {
        return;
    }

    let connect_fut = tokio::time::timeout(
        config.connect_timeout,
        TcpStream::connect(config.upstream_addr),
    );

    let mut outbound = tokio::select! {
        res = connect_fut => match res {
            Ok(Ok(stream)) => stream,
            _ => return,
        },
        changed = shutdown.changed() => {
            if changed.is_err() || *shutdown.borrow() {
                return;
            }
            return;
        }
    };

    tokio::select! {
        res = tokio::io::copy_bidirectional(&mut inbound, &mut outbound) => {
            if let Ok((to_up, to_client)) = res {
                metrics.bytes_to_upstream.fetch_add(to_up, Ordering::Relaxed);
                metrics.bytes_to_client.fetch_add(to_client, Ordering::Relaxed);
            }
        }
        changed = shutdown.changed() => {
            let _ = changed;
        }
    }
}

pub async fn start_proxy(listener: TcpListener, config: ProxyConfig) -> io::Result<ProxyHandle> {
    let local_addr = listener.local_addr()?;
    let metrics = Arc::new(ProxyMetrics::new());
    let semaphore = Arc::new(Semaphore::new(config.max_connections.max(1)));
    let (shutdown_tx, mut shutdown_rx) = watch::channel(false);

    let server_metrics = Arc::clone(&metrics);
    let server_task = tokio::spawn(async move {
        let mut tasks = JoinSet::new();

        loop {
            if *shutdown_rx.borrow() {
                break;
            }

            tokio::select! {
                Some(_) = tasks.join_next(), if !tasks.is_empty() => {}
                accepted = listener.accept() => {
                    let (inbound, _peer) = accepted?;
                    let Ok(permit) = Arc::clone(&semaphore).try_acquire_owned() else {
                        server_metrics
                            .rejected_connections
                            .fetch_add(1, Ordering::Relaxed);
                        drop(inbound);
                        continue;
                    };

                    server_metrics
                        .total_accepted
                        .fetch_add(1, Ordering::Relaxed);
                    let guard = ActiveConnectionGuard::enter(Arc::clone(&server_metrics), permit);
                    let conn_metrics = Arc::clone(&server_metrics);
                    let conn_shutdown = shutdown_rx.clone();
                    let conn_config = config.clone();

                    tasks.spawn(forward_connection(
                        inbound,
                        conn_config,
                        conn_metrics,
                        conn_shutdown,
                        guard,
                    ));
                }
                changed = shutdown_rx.changed() => {
                    if changed.is_err() || *shutdown_rx.borrow() {
                        break;
                    }
                }
            }
        }

        while tasks.join_next().await.is_some() {}
        Ok(())
    });

    Ok(ProxyHandle {
        local_addr,
        metrics,
        shutdown_tx,
        server_task,
    })
}
