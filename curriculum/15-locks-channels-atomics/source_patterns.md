# 第 15 课真实项目源码精读指南

## 检索目标（用于关联的本地 Rust 仓库）

在关联仓库中观察共享状态同步、通道通信与原子指标的真实工程实践：
1. `Arc<Mutex<...>>` 或 `Arc<RwLock<...>>` 的结构体字段封装与临界区控制。
2. `mpsc::channel` / `mpsc::sync_channel`（或 `crossbeam`/`flume` 通道）的生产者-消费者管道与关闭逻辑。
3. `AtomicU64` / `AtomicUsize` / `AtomicBool` 配合 `Ordering::Relaxed` / `Acquire` / `Release` 的指标收集或取消令牌（Cancellation Flag）。

## 推荐 `rg` 检索模式

```bash
rg -n "Arc<(Mutex|RwLock)<" --type rust
rg -n "mpsc::(channel|sync_channel)" --type rust
rg -n "Atomic(Bool|Usize|U64|I64)::" --type rust
rg -n "Ordering::(Relaxed|Acquire|Release|AcqRel|SeqCst)" --type rust
```

## 黑盒降噪提示

- 如果项目中看到 `parking_lot::Mutex` 或 `dashmap::DashMap`，告诉学习者它们与标准库 `Mutex`/`RwLock` 心智模型完全一致，只是去掉了中毒机制或引入了分片锁以换取更高吞吐。
- 若看到 `tokio::sync::Mutex` 或 `tokio::sync::mpsc`，提示那是第 19 课异步通信的内容，注意“不要跨越 `.await` 持有标准库同步锁”的规则届时会重点剖析。

## 兜底赏析片段（未关联仓库或无匹配时使用）

**来源：工业级后台 Worker 的原子停止信号 + 有界通道优雅停机模式**

```rust
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, mpsc};
use std::thread;

pub struct BackgroundLogger {
    tx: Option<mpsc::SyncSender<String>>,
    dropped_msgs: Arc<std::sync::atomic::AtomicUsize>,
    shutdown: Arc<AtomicBool>,
    handle: Option<thread::JoinHandle<()>>,
}

impl BackgroundLogger {
    pub fn start(capacity: usize) -> Self {
        let (tx, rx) = mpsc::sync_channel::<String>(capacity);
        let dropped_msgs = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let shutdown = Arc::new(AtomicBool::new(false));
        let shutdown_bg = Arc::clone(&shutdown);

        let handle = thread::spawn(move || {
            for line in rx {
                // 实际项目中这里会批量刷盘
                let _ = line;
            }
            shutdown_bg.store(true, Ordering::Release);
        });

        Self {
            tx: Some(tx),
            dropped_msgs,
            shutdown,
            handle: Some(handle),
        }
    }

    /// 非阻塞入队：队列满时宁可丢弃日志并计数，也不阻塞业务线程
    pub fn try_log(&self, msg: String) {
        if let Some(tx) = &self.tx
            && tx.try_send(msg).is_err()
        {
            self.dropped_msgs.fetch_add(1, Ordering::Relaxed);
        }
    }

    pub fn dropped_count(&self) -> usize {
        self.dropped_msgs.load(Ordering::Relaxed)
    }

    pub fn is_stopped(&self) -> bool {
        self.shutdown.load(Ordering::Acquire)
    }
}

impl Drop for BackgroundLogger {
    fn drop(&mut self) {
        // 先 take 并 drop Sender，通知后台循环退出，再 join 等待剩余日志处理完毕
        drop(self.tx.take());
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}
```

**解读要点**：
- **`Option<SyncSender>` + `Drop` 组合拳**：在 `Drop` 中先 `drop(self.tx.take())` 触发通道优雅关闭，再 `handle.join()` 等待后台线程把队列里残余消息全部消费完——这是 Rust 并发组件最经典的 RAII 停机写法。
- **有界队列 + `try_send` + `AtomicUsize`**：日志系统不能反过来拖死主业务，队列满时丢弃并用 `Relaxed` 原子计数器记录丢弃数供监控告警。
- 顺带展示了 Rust 2024 Edition 稳定支持的 **`let` 链式条件**（`if let Some(tx) = &self.tx && tx.try_send(msg).is_err()`）！
