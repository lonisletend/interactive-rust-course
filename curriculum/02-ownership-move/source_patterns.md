# 第 02 课真实项目源码精读指南

## 检索目标（用于关联的本地 Rust 仓库）

在关联仓库中查找所有权转移、析构资源管理与零拷贝置换的真实用法：
1. `impl Drop for ...`：真实项目如何用 RAII 自动释放锁、临时文件、句柄或上报指标。
2. `std::mem::take` / `std::mem::replace`：如何在 `&mut self` 方法中取出字段所有权而不克隆。
3. 消费 `self`（而非 `&self`）的构建器/状态转换方法（如 `pub fn into_inner(self) -> ...`）。

## 推荐 `rg` 检索模式

```bash
rg -n "impl.*Drop for " --type rust
rg -n "mem::(take|replace)\(" --type rust
rg -n "pub fn into_[a-z_]+\(self" --type rust
```

## 黑盒降噪提示

- 如果 `impl Drop` 或 `into_*` 中带有泛型 `<T>`、生命周期 `'a` 或 `Pin`，先告知学习者将其视为黑盒（分别在第 09/10/17 课讲），只关注“谁拥有资源、何时转移、离开作用域如何自动清理”。

## 兜底赏析片段（未关联仓库或无匹配时使用）

**来源：工程中典型的 RAII 计时/清理守卫与 `mem::take` 模式**

```rust
use std::time::Instant;

/// 离开作用域时自动打印耗时，无需像 Go 那样手写 defer 或在每个 return 前埋点
pub struct ScopeTimer {
    label: &'static str,
    start: Instant,
}

impl ScopeTimer {
    pub fn new(label: &'static str) -> Self {
        Self { label, start: Instant::now() }
    }
}

impl Drop for ScopeTimer {
    fn drop(&mut self) {
        let elapsed = self.start.elapsed();
        eprintln!("[timer] {} took {:?}", self.label, elapsed);
    }
}
```

**解读要点**：
- 即使函数内部有多个提前 `return` 或 `?` 报错返回，甚至发生 panic 栈展开，`ScopeTimer` 的 `Drop` 都会被编译器保证执行。
- 对比 Go 的 `defer`（函数级执行）和 Java 的 `try-with-resources`，Rust 的 RAII 是**块作用域级**且由类型系统强制绑定在资源对象本身上。
