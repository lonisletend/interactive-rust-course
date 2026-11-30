use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{broadcast, mpsc, oneshot, watch};

/// 1. Actor 模式示例：用 mpsc + oneshot 管理无锁状态
enum CounterCmd {
    Inc(u64),
    Get(oneshot::Sender<u64>),
}

#[derive(Clone)]
struct CounterHandle {
    tx: mpsc::Sender<CounterCmd>,
}

impl CounterHandle {
    fn spawn() -> Self {
        let (tx, mut rx) = mpsc::channel(32);
        tokio::spawn(async move {
            let mut value = 0u64;
            while let Some(cmd) = rx.recv().await {
                match cmd {
                    CounterCmd::Inc(delta) => value += delta,
                    CounterCmd::Get(reply) => {
                        let _ = reply.send(value);
                    }
                }
            }
        });
        Self { tx }
    }

    async fn inc(&self, delta: u64) {
        let _ = self.tx.send(CounterCmd::Inc(delta)).await;
    }

    async fn get(&self) -> u64 {
        let (reply_tx, reply_rx) = oneshot::channel();
        let _ = self.tx.send(CounterCmd::Get(reply_tx)).await;
        reply_rx.await.expect("counter actor dropped")
    }
}

/// 2. 极简行协议 TCP 回显服务（支持 watch 优雅退出）
async fn serve_echo(listener: TcpListener, mut shutdown: watch::Receiver<bool>) {
    loop {
        if *shutdown.borrow() {
            break;
        }
        tokio::select! {
            accepted = listener.accept() => {
                let Ok((stream, _peer)) = accepted else { break };
                let mut conn_shutdown = shutdown.clone();
                tokio::spawn(async move {
                    let (read_half, mut write_half) = stream.into_split();
                    let mut reader = BufReader::new(read_half);
                    let mut line = String::new();
                    loop {
                        line.clear();
                        tokio::select! {
                            res = reader.read_line(&mut line) => {
                                match res {
                                    Ok(0) | Err(_) => break,
                                    Ok(_) => {
                                        let trimmed = line.trim_end_matches(['\r', '\n']);
                                        let reply = format!("ECHO: {trimmed}\n");
                                        if write_half.write_all(reply.as_bytes()).await.is_err() {
                                            break;
                                        }
                                    }
                                }
                            }
                            _ = conn_shutdown.changed() => {
                                if *conn_shutdown.borrow() {
                                    break;
                                }
                            }
                        }
                    }
                });
            }
            _ = shutdown.changed() => {
                if *shutdown.borrow() {
                    break;
                }
            }
        }
    }
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    println!("=== 1. Actor 模式（mpsc + oneshot） ===");
    let counter = CounterHandle::spawn();
    let c1 = counter.clone();
    let c2 = counter.clone();
    tokio::join!(
        async move {
            c1.inc(10).await;
            c1.inc(5).await;
        },
        async move {
            c2.inc(27).await;
        }
    );
    println!("无锁 Actor 最终计数值: {}", counter.get().await);

    println!("\n=== 2. broadcast 一对多事件广播 ===");
    let (bus_tx, mut sub1) = broadcast::channel(16);
    let mut sub2 = bus_tx.subscribe();
    bus_tx.send("config-v1").expect("has subscribers");
    println!(
        "sub1 收到: {:?}, sub2 收到: {:?}",
        sub1.recv().await,
        sub2.recv().await
    );

    println!("\n=== 3. TCP 行协议服务（127.0.0.1:0 动态端口）+ watch 优雅退出 ===");
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let addr = listener.local_addr()?;
    let (shutdown_tx, shutdown_rx) = watch::channel(false);

    let server_handle = tokio::spawn(serve_echo(listener, shutdown_rx));

    // 客户端连接发送两行文本并读取回显
    let client = TcpStream::connect(addr).await?;
    let (r, mut w) = client.into_split();
    let mut reader = BufReader::new(r);
    let mut buf = String::new();

    for msg in ["hello tokio", "graceful shutdown"] {
        w.write_all(format!("{msg}\n").as_bytes()).await?;
        buf.clear();
        reader.read_line(&mut buf).await?;
        println!("  客户端发送 '{msg}' -> 收到 '{}'", buf.trim_end());
    }
    drop((reader, w));

    // 触发优雅关闭并等待服务任务退出
    let _ = shutdown_tx.send(true);
    server_handle.await.expect("server panicked");
    println!("服务端已优雅退出。");

    // [反例 1] 忘记检查 read_line 返回 Ok(0) 会导致对端断开后 CPU 100% 死循环：
    // loop {
    //     let _ = reader.read_line(&mut line).await?; // 若不判断 Ok(0) 直接继续，死循环！
    // }

    // [反例 2] 在没有流控的公网服务中使用 mpsc::unbounded_channel()：
    // let (tx, rx) = mpsc::unbounded_channel::<Vec<u8>>(); // 消费者慢时无限堆积导致 OOM！

    Ok(())
}
