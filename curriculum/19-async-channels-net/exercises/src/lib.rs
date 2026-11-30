//! 第 19 课练习：异步通道（Actor 模式）、TCP 行协议服务与优雅退出
//!
//! 请实现以下 3 个模块任务，完成后运行 `verify_exercise.sh 19` 验证。

use std::io;
use std::net::SocketAddr;

use tokio::net::TcpListener;
use tokio::sync::{mpsc, oneshot, watch};

/// 任务 1：基于 `mpsc` + `oneshot` 的无锁内存 KV Actor
///
/// 要求：
/// - 内部通过 `tokio::spawn` 启动单个后台任务独占 `HashMap<String, String>`；
/// - `KvActorHandle` 必须可低成本 `Clone`，并发调用 `set` / `get` / `del` 均安全无锁；
/// - 当所有 `KvActorHandle` 被释放后，后台 Actor 任务应自动退出。
#[derive(Clone)]
pub struct KvActorHandle {
    tx: mpsc::Sender<KvCmd>,
}

#[allow(dead_code)]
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
    /// 启动后台 KV Actor，`buffer` 为有界 `mpsc` 通道容量（最小按 1 处理）。
    pub fn spawn(buffer: usize) -> Self {
        let _ = buffer;
        todo!("创建有界 mpsc 通道并 spawn 独占 HashMap 的后台 Actor 任务")
    }

    /// 写入或覆盖键值对，并等待写入完成。
    pub async fn set(&self, key: String, value: String) {
        let _ = (&self.tx, key, value);
        todo!("通过 mpsc + oneshot 发送 Set 命令并等待确认")
    }

    /// 读取键对应的值；不存在时返回 `None`。
    pub async fn get(&self, key: String) -> Option<String> {
        let _ = (&self.tx, key);
        todo!("通过 mpsc + oneshot 发送 Get 命令并获取返回值")
    }

    /// 删除指定键；若原先存在并返回被删状态则返回 `true`，否则返回 `false`。
    pub async fn del(&self, key: String) -> bool {
        let _ = (&self.tx, key);
        todo!("通过 mpsc + oneshot 发送 Del 命令并返回是否删除成功")
    }
}

/// 任务 2：基于 `TcpListener` 的并发文本行协议服务（支持 `watch` 优雅退出）
///
/// 协议规则（每条命令以 `\n` 结尾，忽略末尾 `\r\n` 空白）：
/// - `"PING"`          -> 回复 `"PONG\n"`
/// - `"ECHO <msg>"`    -> 回复 `"<msg>\n"`（`strip_prefix("ECHO ")`）
/// - `"UPPER <msg>"`   -> 回复 `"<MSG 大写>\n"`（`strip_prefix("UPPER ")`）
/// - `"QUIT"`          -> 回复 `"BYE\n"` 并主动关闭该客户端连接
/// - 其他任意命令       -> 回复 `"ERR unknown command\n"`
///
/// 并发与优雅退出要求：
/// 1. 每接受一个客户端连接就派生一个独立异步任务处理（使用 `tokio::task::JoinSet` 跟踪）。
/// 2. 正确处理客户端 EOF（`read_line` 返回 `Ok(0)` 时结束连接循环）与每轮 `line.clear()`。
/// 3. 在 accept 循环**以及**每个连接等待读取的 `select!` 中同时监听 `shutdown`：
///    一旦 `*shutdown.borrow()` 为 `true`（注意检查初始值！），停止接收新连接，
///    中断空闲连接等待，并等待所有连接任务退出完毕。
/// 4. 返回 `Ok(handled_connections)`，表示总共接受并处理过的连接数。
pub async fn run_line_server(
    listener: TcpListener,
    shutdown: watch::Receiver<bool>,
) -> io::Result<usize> {
    let _ = (listener, shutdown);
    todo!("实现并发 TCP 行协议服务与 watch 优雅退出")
}

/// 任务 3：行协议异步客户端辅助函数
///
/// 连接到 `addr`，依次发送 `commands` 中的每条命令（每条自动附加 `\n`），
/// 每次发送后读取一行响应并去掉末尾的 `\r` / `\n`，按顺序收集返回。
pub async fn send_commands(addr: SocketAddr, commands: &[&str]) -> io::Result<Vec<String>> {
    let _ = (addr, commands);
    todo!("连接 TCP 服务，逐条发送命令并读取去换行符后的响应列表")
}
