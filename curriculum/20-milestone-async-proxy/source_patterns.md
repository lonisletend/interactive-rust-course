# 第 20 课真实项目源码精读指南

## 检索目标（用于关联的本地 Rust 仓库）

在关联的代理、网关、RPC 框架或服务型 Rust 仓库中查找生产级网络服务骨架：
1. `Semaphore` / `try_acquire_owned` / `acquire_owned` 连接并发限流实现。
2. `tokio::io::copy_bidirectional` 双向流量转发代码。
3. 结合 `Drop` 实现的 RAII 连接/指标守卫（Guard）与 `JoinSet` 优雅停机回收逻辑。

## 推荐 `rg` 检索模式

```bash
rg -n "copy_bidirectional" --type rust
rg -n "Semaphore::new|try_acquire_owned|acquire_owned" --type rust
rg -n "JoinSet::new|join_next" --type rust
rg -n "impl Drop for .*Guard" --type rust
```

## 黑盒降噪提示

- 如果在开源代理/网关项目（如 `linkerd2-proxy`、`pingora`、`rathole`、`hyper`）中看到 `tower::Service`、`tokio_rustls::TlsAcceptor` 或 `socket2` 参数调优，告诉学习者：那些是分层中间件、TLS 握手和内核 TCP 选项增强，底层连接接入 -> 限流 -> 双向转发 -> 指标守卫 -> 优雅关闭的主干与本课完全一脉相承！

## 兜底赏析片段（未关联仓库或无匹配时使用）

**来源：工业级代理服务中的 RAII 连接生命周期守卫（`ConnectionGuard`）**

```rust
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use tokio::sync::OwnedSemaphorePermit;

/// 将信号量许可与活跃连接计数绑定在同一个 RAII 守卫对象中：
/// 只要守卫被 Drop（无论正常结束、提前返回还是任务被取消），
/// 活跃数与并发名额都会原子性地同步释放。
pub struct ConnectionGuard {
    active: Arc<AtomicUsize>,
    _permit: OwnedSemaphorePermit,
}

impl ConnectionGuard {
    pub fn enter(active: Arc<AtomicUsize>, permit: OwnedSemaphorePermit) -> Self {
        active.fetch_add(1, Ordering::Relaxed);
        Self {
            active,
            _permit: permit,
        }
    }
}

impl Drop for ConnectionGuard {
    fn drop(&mut self) {
        self.active.fetch_sub(1, Ordering::Relaxed);
        // 随后 _permit 自动 Drop，归还 Semaphore 并发名额
    }
}
```

**解读要点**：
- Rust 的 `Drop` 顺序是先运行 `Drop::drop(&mut self)`，再按字段声明顺序依次 Drop 各字段——先扣减 `active`，再释放 `_permit`，确保新连接抢到许可进入时不会短暂观察到 `active > max_connections` 的假峰值！
- 这是系统编程中 **“把不变量编码进类型生命周期”** 的经典典范。
