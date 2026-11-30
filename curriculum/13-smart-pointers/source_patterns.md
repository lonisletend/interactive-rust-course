# 第 13 课真实项目源码精读指南

## 检索目标（用于关联的本地 Rust 仓库）

在关联仓库中定位智能指针与写时复制的真实工程用法：
1. `Box<dyn ...>` 或递归 AST/表达式定义中的 `Box<Self>`。
2. 单线程内部可变性：`Cell<...>`、`RefCell<...>` 或 `Rc<RefCell<...>>`。
3. 零拷贝文本/路径/字节处理接口中的 `Cow<'_, str>` / `Cow<'_, [u8]>`。
4. `Arc::downgrade` / `Rc::downgrade` 与 `.upgrade()` 的弱引用防泄漏模式。

## 推荐 `rg` 检索模式

```bash
rg -n "\bCow<[^>]+>" --type rust
rg -n "\b(Rc|Arc)::(clone|downgrade)\(" --type rust
rg -n "\b(RefCell|Cell)::new\(" --type rust
rg -n "Box<dyn " --type rust
```

## 黑盒降噪提示

- 如果在真实项目中看到 `Arc<RwLock<...>>` 或 `Arc<Mutex<...>>`，先聚焦外层 `Arc` 的共享所有权职责，锁与线程安全机制将在第 14–15 课系统展开。
- 若看到 `OnceCell` / `OnceLock` / `LazyLock`，告知学习者它们本质上是“只能初始化一次的内部可变性容器”，底层思想与 `RefCell` 一脉相承。

## 兜底赏析片段（未关联仓库或无匹配时使用）

**来源：Rust 标准库 `std::path::Path::to_string_lossy` 风格的 `Cow` 零拷贝规范化模式**

```rust
use std::borrow::Cow;

/// 将用户输入中的控制字符替换为空格：
/// 绝大多数正常输入直接走零分配借用路径，只有在检测到异常字符时才分配 String。
pub fn sanitize_log_field(raw: &str) -> Cow<'_, str> {
    if !raw.chars().any(|c| c.is_control()) {
        return Cow::Borrowed(raw);
    }

    let cleaned: String = raw
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    Cow::Owned(cleaned)
}
```

**解读要点**：
- 返回类型 `Cow<'_, str>` 把“是否发生堆分配”延迟到运行期按需决策，同时对调用方保持统一抽象（`Cow<'_, str>` 实现了 `Deref<Target = str>` 与 `Display`，可直接当 `&str` 使用）。
- 先做一次只读快速路径扫描（Fast Path），在无控制字符的 99% 场景下彻底避免堆内存分配，这是 Rust 生态（如 `serde`、`percent-encoding`、`regex`）最常用的零成本优化手法之一。
