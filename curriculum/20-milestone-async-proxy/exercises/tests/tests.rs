use std::net::SocketAddr;
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::watch;

use lesson20_exercises::{ProxyConfig, start_proxy};

/// 启动测试用上游 TCP Echo 服务（绑定 127.0.0.1:0）
async fn spawn_echo_upstream() -> (SocketAddr, watch::Sender<bool>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind upstream");
    let addr = listener.local_addr().expect("upstream local_addr");
    let (tx, mut rx) = watch::channel(false);

    tokio::spawn(async move {
        loop {
            tokio::select! {
                accepted = listener.accept() => {
                    let Ok((mut stream, _)) = accepted else { break };
                    let mut conn_rx = rx.clone();
                    tokio::spawn(async move {
                        let mut buf = [0u8; 1024];
                        loop {
                            tokio::select! {
                                res = stream.read(&mut buf) => {
                                    match res {
                                        Ok(0) | Err(_) => break,
                                        Ok(n) => {
                                            if stream.write_all(&buf[..n]).await.is_err() {
                                                break;
                                            }
                                        }
                                    }
                                }
                                _ = conn_rx.changed() => break,
                            }
                        }
                    });
                }
                _ = rx.changed() => break,
            }
        }
    });

    (addr, tx)
}

#[tokio::test]
async fn test_proxy_bidirectional_forwarding_and_metrics() {
    let (upstream_addr, upstream_stop) = spawn_echo_upstream().await;
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind proxy");

    let proxy = start_proxy(
        listener,
        ProxyConfig {
            upstream_addr,
            max_connections: 4,
            connect_timeout: Duration::from_secs(2),
        },
    )
    .await
    .expect("start proxy");

    let mut client = TcpStream::connect(proxy.local_addr())
        .await
        .expect("connect proxy");
    let msg = b"rust-2024-async-proxy-payload";
    client.write_all(msg).await.expect("write");
    client.shutdown().await.expect("half-close write");

    let mut echoed = Vec::new();
    tokio::time::timeout(Duration::from_secs(3), client.read_to_end(&mut echoed))
        .await
        .expect("read timed out")
        .expect("read io");
    assert_eq!(echoed, msg);

    let snap = tokio::time::timeout(Duration::from_secs(3), proxy.shutdown())
        .await
        .expect("shutdown timed out")
        .expect("shutdown io");
    let _ = upstream_stop.send(true);

    assert_eq!(snap.total_accepted, 1);
    assert_eq!(snap.active_connections, 0);
    assert_eq!(snap.rejected_connections, 0);
    assert_eq!(snap.bytes_to_upstream, msg.len() as u64);
    assert_eq!(snap.bytes_to_client, msg.len() as u64);
}

#[tokio::test]
async fn test_proxy_concurrent_clients() {
    let (upstream_addr, upstream_stop) = spawn_echo_upstream().await;
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind proxy");

    let proxy = start_proxy(
        listener,
        ProxyConfig {
            upstream_addr,
            max_connections: 10,
            connect_timeout: Duration::from_secs(2),
        },
    )
    .await
    .expect("start proxy");
    let proxy_addr = proxy.local_addr();

    let mut handles = Vec::new();
    let mut expected_total_bytes = 0u64;
    for i in 0..5 {
        let payload = format!("concurrent-client-{i}-message");
        expected_total_bytes += payload.len() as u64;
        handles.push(tokio::spawn(async move {
            let mut stream = TcpStream::connect(proxy_addr).await?;
            stream.write_all(payload.as_bytes()).await?;
            stream.shutdown().await?;
            let mut buf = Vec::new();
            stream.read_to_end(&mut buf).await?;
            assert_eq!(buf, payload.as_bytes());
            Ok::<_, std::io::Error>(())
        }));
    }

    for h in handles {
        tokio::time::timeout(Duration::from_secs(3), h)
            .await
            .expect("client timed out")
            .expect("client panicked")
            .expect("client io");
    }

    let snap = tokio::time::timeout(Duration::from_secs(3), proxy.shutdown())
        .await
        .expect("shutdown timed out")
        .expect("shutdown io");
    let _ = upstream_stop.send(true);

    assert_eq!(snap.total_accepted, 5);
    assert_eq!(snap.active_connections, 0);
    assert_eq!(snap.rejected_connections, 0);
    assert_eq!(snap.bytes_to_upstream, expected_total_bytes);
    assert_eq!(snap.bytes_to_client, expected_total_bytes);
}

#[tokio::test]
async fn test_proxy_semaphore_connection_limit() {
    let (upstream_addr, upstream_stop) = spawn_echo_upstream().await;
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind proxy");

    let proxy = start_proxy(
        listener,
        ProxyConfig {
            upstream_addr,
            max_connections: 2,
            connect_timeout: Duration::from_secs(2),
        },
    )
    .await
    .expect("start proxy");
    let proxy_addr = proxy.local_addr();
    let metrics = proxy.metrics();

    // 建立 2 个活跃连接并通过一次回显确认两者均已占满信号量名额
    let mut c1 = TcpStream::connect(proxy_addr).await.expect("c1");
    let mut c2 = TcpStream::connect(proxy_addr).await.expect("c2");
    for (idx, c) in [&mut c1, &mut c2].into_iter().enumerate() {
        let ping = format!("p{idx}");
        c.write_all(ping.as_bytes()).await.expect("write ping");
        let mut buf = [0u8; 2];
        tokio::time::timeout(Duration::from_secs(2), c.read_exact(&mut buf))
            .await
            .expect("ping timed out")
            .expect("read ping");
        assert_eq!(&buf, ping.as_bytes());
    }
    assert_eq!(metrics.snapshot().active_connections, 2);

    // 第 3 个连接超出 max_connections = 2，应被立即拒绝关闭
    let mut c3 = TcpStream::connect(proxy_addr).await.expect("c3");
    let mut buf = [0u8; 16];
    let n = tokio::time::timeout(Duration::from_secs(2), c3.read(&mut buf))
        .await
        .expect("rejected client should close promptly")
        .unwrap_or(0);
    assert_eq!(n, 0);

    // 等待 rejected 计数更新可见
    tokio::time::timeout(Duration::from_secs(1), async {
        while metrics.snapshot().rejected_connections == 0 {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .expect("rejected_connections 应当增加");

    assert!(metrics.snapshot().active_connections <= 2);

    // 释放前 2 个连接后，名额自动归还，新连接必须可以正常转发
    drop(c1);
    drop(c2);
    tokio::time::timeout(Duration::from_secs(2), async {
        while metrics.snapshot().active_connections > 0 {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .expect("连接关闭后 active_connections 应当归零");

    let mut c4 = TcpStream::connect(proxy_addr).await.expect("c4");
    c4.write_all(b"recovered").await.expect("write c4");
    c4.shutdown().await.expect("shutdown c4");
    let mut out = Vec::new();
    tokio::time::timeout(Duration::from_secs(2), c4.read_to_end(&mut out))
        .await
        .expect("c4 read timed out")
        .expect("c4 read io");
    assert_eq!(out, b"recovered");

    let snap = tokio::time::timeout(Duration::from_secs(3), proxy.shutdown())
        .await
        .expect("shutdown timed out")
        .expect("shutdown io");
    let _ = upstream_stop.send(true);

    assert_eq!(snap.total_accepted, 3);
    assert!(snap.rejected_connections >= 1);
    assert_eq!(snap.active_connections, 0);
}

#[tokio::test]
async fn test_proxy_graceful_shutdown_and_upstream_failure_cleanup() {
    // 场景 A：代理连接不可达上游端口，失败后必须归还名额且 active_connections 归零
    let closed_listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let unreachable_addr = closed_listener.local_addr().expect("addr");
    drop(closed_listener);

    let proxy_listener_a = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let proxy_a = start_proxy(
        proxy_listener_a,
        ProxyConfig {
            upstream_addr: unreachable_addr,
            max_connections: 1,
            connect_timeout: Duration::from_millis(300),
        },
    )
    .await
    .expect("start proxy_a");

    let mut bad_client = TcpStream::connect(proxy_a.local_addr())
        .await
        .expect("connect");
    let mut tmp = [0u8; 8];
    let _ = tokio::time::timeout(Duration::from_secs(2), bad_client.read(&mut tmp)).await;

    let snap_a = tokio::time::timeout(Duration::from_secs(2), proxy_a.shutdown())
        .await
        .expect("proxy_a shutdown timed out")
        .expect("proxy_a shutdown io");
    assert_eq!(snap_a.total_accepted, 1);
    assert_eq!(snap_a.active_connections, 0);

    // 场景 B：有活跃长连接存在时触发优雅退出，代理必须在短时间内完成关闭且 active_connections 归零
    let (upstream_addr, upstream_stop) = spawn_echo_upstream().await;
    let proxy_listener_b = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let proxy_b = start_proxy(
        proxy_listener_b,
        ProxyConfig {
            upstream_addr,
            max_connections: 4,
            connect_timeout: Duration::from_secs(2),
        },
    )
    .await
    .expect("start proxy_b");

    let mut idle_client = TcpStream::connect(proxy_b.local_addr())
        .await
        .expect("connect");
    idle_client.write_all(b"hi").await.expect("write");
    let mut ack = [0u8; 2];
    idle_client.read_exact(&mut ack).await.expect("read");
    assert_eq!(&ack, b"hi");

    // 客户端不关闭，直接优雅停止代理
    let snap_b = tokio::time::timeout(Duration::from_secs(2), proxy_b.shutdown())
        .await
        .expect("存在活跃连接时优雅关闭超时")
        .expect("proxy_b shutdown io");
    let _ = upstream_stop.send(true);

    assert_eq!(snap_b.total_accepted, 1);
    assert_eq!(snap_b.active_connections, 0);
}
