# 第 14 课真实项目源码精读指南

## 检索目标（用于关联的本地 Rust 仓库）

在关联仓库中观察多线程任务分发与 `Send`/`Sync` 约束在真实工程中的写法：
1. `std::thread::spawn`、`thread::Builder::new().name(...)` 或 `std::thread::scope`。
2. Trait 定义或泛型边界中的 `+ Send + Sync`、`+ Send + 'static`。
3. 为自定义类型（或测试代码）编写的编译期 `Send`/`Sync` 静态断言。

## 推荐 `rg` 检索模式

```bash
rg -n "thread::(scope|spawn|Builder)" --type rust
rg -n "Send \+ Sync" --type rust
rg -n "FnOnce\(.+\).*Send \+ 'static" --type rust
```

## 黑盒降噪提示

- 如果在项目中看到 `rayon::prelude::*`（`.par_iter()`），可以告诉学习者 Rayon 的工作窃取并行迭代器底层正是构建在类似 `thread::scope` + `Send`/`Sync` 契约之上的。
- 若看到 `unsafe impl Send for ...` 或 `unsafe impl Sync for ...`，先标记为第 23 课（Unsafe Rust）内容，今天重点理解安全 Rust 如何通过组合自动推导 `Send`/`Sync`。

## 兜底赏析片段（未关联仓库或无匹配时使用）

**来源：基于 `std::thread::scope` 的零拷贝并行文件哈希/行统计分治模式**

```rust
use std::thread;

/// 在不克隆输入切片的前提下，并行计算每个分片的字节总和与最大字节值。
pub fn inspect_buffers(buffers: &[&[u8]]) -> (usize, u8) {
    if buffers.is_empty() {
        return (0, 0);
    }

    let workers = thread::available_parallelism()
        .map(usize::from)
        .unwrap_or(1)
        .min(buffers.len());
    let chunk_size = buffers.len().div_ceil(workers);

    thread::scope(|s| {
        let handles: Vec<_> = buffers
            .chunks(chunk_size)
            .map(|slice| {
                s.spawn(move || {
                    let mut total_bytes = 0usize;
                    let mut max_byte = 0u8;
                    for buf in slice {
                        total_bytes += buf.len();
                        if let Some(&m) = buf.iter().max() {
                            max_byte = max_byte.max(m);
                        }
                    }
                    (total_bytes, max_byte)
                })
            })
            .collect();

        handles.into_iter().fold((0, 0), |(acc_len, acc_max), h| {
            let (len, max) = h.join().expect("inspector thread panicked");
            (acc_len + len, acc_max.max(max))
        })
    })
}
```

**解读要点**：
- `thread::available_parallelism()` 是现代 Rust 获取物理/逻辑并发度的标准方式，配合 `.min(buffers.len())` 避免创建无意义的空闲线程。
- 整个并行归约过程**零堆拷贝、零锁竞争**：输入是嵌套切片 `&[&[u8]]`，因为 `u8: Sync`，所以 `&[&[u8]]` 天然可跨作用域线程安全共享；各线程只操作自己的局部变量，仅在最后 `join` 归约结果。
