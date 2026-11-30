use std::io;
use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{OwnedSemaphorePermit, Semaphore, watch};
use tokio::task::JoinSet;

#[derive(Default)]
struct Metrics {
    accepted: AtomicUsize,
    active: AtomicUsize,
    rejected: AtomicUsize,
    bytes_up: AtomicU64,
    bytes_down: AtomicU64,
}

struct ActiveGuard {
    metrics: Arc<Metrics>,
    _permit: OwnedSemaphorePermit,
}

impl ActiveGuard {
    fn new(metrics: Arc<Metrics>, permit: OwnedSemaphorePermit) -> Self {
        metrics.active.fetch_add(1, Ordering::Relaxed);
        Self {
            metrics,
            _permit: permit,
        }
    }
}

impl Drop for ActiveGuard {
    fn drop(&mut self) {
        self.metrics.active.fetch_sub(1, Ordering::Relaxed);
    }
}

/// 启动一个极简上游回显服务用于本地演示
async fn spawn_upstream_echo() -> io::Result<(SocketAddr, watch::Sender<bool>)> {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let addr = listener.local_addr()?;
    let (tx, mut rx) = watch::channel(false);

    tokio::spawn(async move {
        loop {
            tokio::select! {
                Ok((mut socket, _)) = listener.accept() => {
                    tokio::spawn(async move {
                        let mut buf = [0u8; 1024];
                        loop {
                            match socket.read(&mut buf).await {
                                Ok(0) | Err(_) => break,
                                Ok(n) => {
                                    if socket.write_all(&buf[..n]).await.is_err() {
                                        break;
                                    }
                                }
                            }
                        }
                    });
                }
                _ = rx.changed() => break,
            }
        }
    });

    Ok((addr, tx))
}

#[tokio::main]
async fn main() -> io::Result<()> {
    let (upstream_addr, upstream_stop) = spawn_upstream_echo().await?;
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let proxy_addr = listener.local_addr()?;

    let metrics = Arc::new(Metrics::default());
    let semaphore = Arc::new(Semaphore::new(2));
    let (shutdown_tx, mut shutdown_rx) = watch::channel(false);

    let proxy_metrics = Arc::clone(&metrics);
    let proxy_task = tokio::spawn(async move {
        let mut tasks = JoinSet::new();
        loop {
            if *shutdown_rx.borrow() {
                break;
            }
            tokio::select! {
                Some(_) = tasks.join_next(), if !tasks.is_empty() => {}
                accepted = listener.accept() => {
                    let Ok((mut inbound, _)) = accepted else { break };
                    let Ok(permit) = Arc::clone(&semaphore).try_acquire_owned() else {
                        proxy_metrics.rejected.fetch_add(1, Ordering::Relaxed);
                        drop(inbound);
                        continue;
                    };
                    proxy_metrics.accepted.fetch_add(1, Ordering::Relaxed);
                    let guard = ActiveGuard::new(Arc::clone(&proxy_metrics), permit);
                    let m = Arc::clone(&proxy_metrics);
                    let mut conn_stop = shutdown_rx.clone();

                    tasks.spawn(async move {
                        let _guard = guard;
                        let Ok(Ok(mut outbound)) = tokio::time::timeout(
                            Duration::from_secs(2),
                            TcpStream::connect(upstream_addr),
                        )
                        .await else {
                            return;
                        };
                        tokio::select! {
                            res = tokio::io::copy_bidirectional(&mut inbound, &mut outbound) => {
                                if let Ok((up, down)) = res {
                                    m.bytes_up.fetch_add(up, Ordering::Relaxed);
                                    m.bytes_down.fetch_add(down, Ordering::Relaxed);
                                }
                            }
                            _ = conn_stop.changed() => {}
                        }
                    });
                }
                _ = shutdown_rx.changed() => break,
            }
        }
        while tasks.join_next().await.is_some() {}
    });

    // 通过代理发送测试数据并验证回显
    let mut client = TcpStream::connect(proxy_addr).await?;
    let payload = b"hello async proxy!";
    client.write_all(payload).await?;
    client.shutdown().await?;

    let mut echoed = Vec::new();
    client.read_to_end(&mut echoed).await?;
    println!("通过代理收到上游回显: {}", String::from_utf8_lossy(&echoed));

    // 优雅关闭代理并打印指标
    let _ = shutdown_tx.send(true);
    proxy_task.await.expect("proxy panicked");
    let _ = upstream_stop.send(true);

    println!(
        "代理统计 -> accepted={}, active={}, rejected={}, bytes_up={}, bytes_down={}",
        metrics.accepted.load(Ordering::Relaxed),
        metrics.active.load(Ordering::Relaxed),
        metrics.rejected.load(Ordering::Relaxed),
        metrics.bytes_up.load(Ordering::Relaxed),
        metrics.bytes_down.load(Ordering::Relaxed),
    );

    // [反例] 先 spawn 再在任务内 acquire_owned()，洪峰流量会瞬间创建海量挂起任务耗尽内存/FD：
    // let sem = Arc::clone(&semaphore);
    // tokio::spawn(async move {
    //     let _permit = sem.acquire_owned().await.unwrap(); // 应当在 spawn 之前限流！
    // });

    Ok(())
}
