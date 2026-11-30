use std::time::Duration;

use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::watch;

use lesson19_exercises::{KvActorHandle, run_line_server, send_commands};

#[tokio::test]
async fn test_kv_actor_concurrent_operations() {
    let kv = KvActorHandle::spawn(16);

    let mut handles = Vec::new();
    for i in 0..8 {
        let client = kv.clone();
        handles.push(tokio::spawn(async move {
            client.set(format!("k{i}"), format!("v{i}")).await;
        }));
    }
    for h in handles {
        h.await.expect("writer panicked");
    }

    assert_eq!(kv.get(String::from("k3")).await, Some(String::from("v3")));
    assert_eq!(kv.get(String::from("missing")).await, None);
    assert!(kv.del(String::from("k3")).await);
    assert!(!kv.del(String::from("k3")).await);
    assert_eq!(kv.get(String::from("k3")).await, None);
}

#[tokio::test]
async fn test_line_server_protocol_commands() {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let addr = listener.local_addr().expect("local_addr");
    let (shutdown_tx, shutdown_rx) = watch::channel(false);

    let server = tokio::spawn(run_line_server(listener, shutdown_rx));

    let responses = tokio::time::timeout(
        Duration::from_secs(3),
        send_commands(addr, &["PING", "ECHO hello rust", "UPPER async", "NOPE", "QUIT"]),
    )
    .await
    .expect("client timed out")
    .expect("client io error");

    assert_eq!(
        responses,
        vec![
            String::from("PONG"),
            String::from("hello rust"),
            String::from("ASYNC"),
            String::from("ERR unknown command"),
            String::from("BYE"),
        ]
    );

    let _ = shutdown_tx.send(true);
    let handled = tokio::time::timeout(Duration::from_secs(3), server)
        .await
        .expect("server shutdown timed out")
        .expect("server panicked")
        .expect("server io error");
    assert_eq!(handled, 1);
}

#[tokio::test]
async fn test_line_server_multiple_concurrent_clients() {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let addr = listener.local_addr().expect("local_addr");
    let (shutdown_tx, shutdown_rx) = watch::channel(false);

    let server = tokio::spawn(run_line_server(listener, shutdown_rx));

    let mut clients = Vec::new();
    for idx in 0..4 {
        clients.push(tokio::spawn(async move {
            let cmd = format!("ECHO client-{idx}");
            let res = send_commands(addr, &["PING", &cmd, "QUIT"]).await?;
            Ok::<_, std::io::Error>(res)
        }));
    }

    for (idx, task) in clients.into_iter().enumerate() {
        let replies = tokio::time::timeout(Duration::from_secs(3), task)
            .await
            .expect("client timed out")
            .expect("client panicked")
            .expect("client io error");
        assert_eq!(replies, vec!["PONG", &format!("client-{idx}"), "BYE"]);
    }

    let _ = shutdown_tx.send(true);
    let handled = tokio::time::timeout(Duration::from_secs(3), server)
        .await
        .expect("shutdown timed out")
        .expect("server panicked")
        .expect("server io error");
    assert_eq!(handled, 4);
}

#[tokio::test]
async fn test_line_server_graceful_shutdown_closes_idle_connection() {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let addr = listener.local_addr().expect("local_addr");
    let (shutdown_tx, shutdown_rx) = watch::channel(false);

    let server = tokio::spawn(run_line_server(listener, shutdown_rx));

    // 建立一个保持空闲不发送 QUIT 的连接
    let stream = TcpStream::connect(addr).await.expect("connect");
    let (read_half, mut write_half) = stream.into_split();
    let mut reader = BufReader::new(read_half);
    write_half.write_all(b"PING\n").await.expect("write");
    let mut reply = String::new();
    reader.read_line(&mut reply).await.expect("read");
    assert_eq!(reply.trim_end(), "PONG");

    // 即使客户端仍然保持连接，触发 watch 关闭后服务端也必须在短时间内退出
    let _ = shutdown_tx.send(true);
    let handled = tokio::time::timeout(Duration::from_secs(2), server)
        .await
        .expect("优雅退出超时：活跃空闲连接可能未监听 shutdown 信号")
        .expect("server panicked")
        .expect("server io error");
    assert_eq!(handled, 1);

    // 服务端退出后，客户端读端应当看到 EOF（0 字节）
    reply.clear();
    let eof = tokio::time::timeout(Duration::from_secs(2), reader.read_line(&mut reply))
        .await
        .expect("read eof timed out")
        .expect("read eof io");
    assert_eq!(eof, 0);
}
