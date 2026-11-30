use std::collections::HashMap;
use std::io;
use std::net::SocketAddr;

use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{mpsc, oneshot, watch};
use tokio::task::JoinSet;

#[derive(Clone)]
pub struct KvActorHandle {
    tx: mpsc::Sender<KvCmd>,
}

enum KvCmd {
    Set {
        key: String,
        value: String,
        reply: oneshot::Sender<()>,
    },
    Get {
        key: String,
        reply: oneshot::Sender<Option<String>>,
    },
    Del {
        key: String,
        reply: oneshot::Sender<bool>,
    },
}

impl KvActorHandle {
    pub fn spawn(buffer: usize) -> Self {
        let (tx, mut rx) = mpsc::channel(buffer.max(1));
        tokio::spawn(async move {
            let mut store = HashMap::new();
            while let Some(cmd) = rx.recv().await {
                match cmd {
                    KvCmd::Set { key, value, reply } => {
                        store.insert(key, value);
                        let _ = reply.send(());
                    }
                    KvCmd::Get { key, reply } => {
                        let _ = reply.send(store.get(&key).cloned());
                    }
                    KvCmd::Del { key, reply } => {
                        let _ = reply.send(store.remove(&key).is_some());
                    }
                }
            }
        });
        Self { tx }
    }

    pub async fn set(&self, key: String, value: String) {
        let (reply_tx, reply_rx) = oneshot::channel();
        if self
            .tx
            .send(KvCmd::Set {
                key,
                value,
                reply: reply_tx,
            })
            .await
            .is_ok()
        {
            let _ = reply_rx.await;
        }
    }

    pub async fn get(&self, key: String) -> Option<String> {
        let (reply_tx, reply_rx) = oneshot::channel();
        self.tx
            .send(KvCmd::Get {
                key,
                reply: reply_tx,
            })
            .await
            .ok()?;
        reply_rx.await.ok().flatten()
    }

    pub async fn del(&self, key: String) -> bool {
        let (reply_tx, reply_rx) = oneshot::channel();
        if self
            .tx
            .send(KvCmd::Del {
                key,
                reply: reply_tx,
            })
            .await
            .is_err()
        {
            return false;
        }
        reply_rx.await.unwrap_or(false)
    }
}

async fn handle_client(stream: TcpStream, mut shutdown: watch::Receiver<bool>) {
    let (read_half, mut write_half) = stream.into_split();
    let mut reader = BufReader::new(read_half);
    let mut line = String::new();

    loop {
        if *shutdown.borrow() {
            break;
        }
        line.clear();
        tokio::select! {
            read_res = reader.read_line(&mut line) => {
                match read_res {
                    Ok(0) | Err(_) => break,
                    Ok(_) => {
                        let cmd = line.trim_end_matches(['\r', '\n']);
                        let (reply, should_close) = if cmd == "PING" {
                            (String::from("PONG\n"), false)
                        } else if let Some(msg) = cmd.strip_prefix("ECHO ") {
                            (format!("{msg}\n"), false)
                        } else if let Some(msg) = cmd.strip_prefix("UPPER ") {
                            (format!("{}\n", msg.to_uppercase()), false)
                        } else if cmd == "QUIT" {
                            (String::from("BYE\n"), true)
                        } else {
                            (String::from("ERR unknown command\n"), false)
                        };

                        if write_half.write_all(reply.as_bytes()).await.is_err() {
                            break;
                        }
                        if should_close {
                            break;
                        }
                    }
                }
            }
            changed = shutdown.changed() => {
                if changed.is_err() || *shutdown.borrow() {
                    break;
                }
            }
        }
    }
}

pub async fn run_line_server(
    listener: TcpListener,
    mut shutdown: watch::Receiver<bool>,
) -> io::Result<usize> {
    let mut handled = 0usize;
    let mut tasks = JoinSet::new();

    loop {
        if *shutdown.borrow() {
            break;
        }
        tokio::select! {
            accepted = listener.accept() => {
                let (stream, _peer) = accepted?;
                handled += 1;
                let conn_shutdown = shutdown.clone();
                tasks.spawn(handle_client(stream, conn_shutdown));
            }
            changed = shutdown.changed() => {
                if changed.is_err() || *shutdown.borrow() {
                    break;
                }
            }
        }
    }

    while tasks.join_next().await.is_some() {}
    Ok(handled)
}

pub async fn send_commands(addr: SocketAddr, commands: &[&str]) -> io::Result<Vec<String>> {
    let stream = TcpStream::connect(addr).await?;
    let (read_half, mut write_half) = stream.into_split();
    let mut reader = BufReader::new(read_half);
    let mut out = Vec::with_capacity(commands.len());
    let mut buf = String::new();

    for cmd in commands {
        write_half.write_all(format!("{cmd}\n").as_bytes()).await?;
        write_half.flush().await?;
        buf.clear();
        let n = reader.read_line(&mut buf).await?;
        if n == 0 {
            break;
        }
        out.push(buf.trim_end_matches(['\r', '\n']).to_string());
    }

    Ok(out)
}
