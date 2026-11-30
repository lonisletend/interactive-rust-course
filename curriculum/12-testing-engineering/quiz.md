# 第 12 课概念微测验（供 Skill 交互提问使用，严禁提前展示参考解析）

## 题 1：单元测试与集成测试的可见性边界

假设 `src/lib.rs` 中定义了一个私有函数 `fn normalize_key(s: &str) -> String`（没有 `pub`）。
1. 放在 `src/lib.rs` 底部的 `#[cfg(test)] mod tests` 能否调用它？
2. 放在 `tests/integration.rs` 中的测试函数能否调用它？

> 参考解析：
> 1. **可以**。子模块可以访问父模块的私有条目，`#[cfg(test)] mod tests` 是 `src/lib.rs` 的子模块，因此能直接测试私有实现细节。
> 2. **不能**。`tests/*.rs` 中的每个文件都会被 Cargo 编译为独立的外部 crate，只能访问被测试库的 `pub` 公共 API，用于从外部用户视角验证接口契约。

---

## 题 2：为什么不推荐写裸的 `#[should_panic]`？

对比以下两种写法，为什么工程实践强烈推荐写法 B？

```rust
// 写法 A
#[test]
#[should_panic]
fn test_div_zero() {
    divide(10, 0);
}

// 写法 B
#[test]
#[should_panic(expected = "divisor must not be zero")]
fn test_div_zero() {
    divide(10, 0);
}
```

> 参考解析：
> 写法 A 只要函数里发生**任何** panic（包括 `todo!()` 未实现、索引越界、前置 setup 里的 `.unwrap()` 失败）都会让测试“假绿通过”，掩盖真实 Bug！
> 写法 B 通过 `expected = "..."` 断言 panic 消息必须包含预期子串，确保代码确实因为我们期望的那个原因而 panic。

---

## 题 3：为什么 Cargo Features 必须是可加性的（Additive）？

假设某个库设计了两个互斥特性：`v1` 和 `v2`，开启 `v2` 会把函数 `fn connect()` 的返回值从 `ConnV1` 改成 `ConnV2`。当下游应用同时引入了依赖 `v1` 的库 A 和依赖 `v2` 的库 B 时会发生什么？

> 参考解析：
> Cargo 在依赖解析阶段会对同一版本的 crate 执行 **Feature Unification（特性合并）**，最终只会以同时启用 `v1` 和 `v2` 的状态编译该库一次！
> 互斥特性会导致合并后直接编译失败或破坏其中一方调用者的签名。因此 Cargo Feature 只能“新增能力/新增 trait impl/更严格或更丰富的功能”，而不能删除或破坏原有公共 API。

---

## 题 4：为什么文档注释里的代码块（Doctest）对工程极其重要？

相比在 README.md 里手写代码示例，把示例写在 `///` 文档注释的 ` ```rust ` 代码块中有什么独特优势？

> 参考解析：
> `cargo test` 会把 `///` 中的 Rust 代码块当作独立程序自动**编译并执行**（Doctest）。一旦你重命名函数、修改参数类型或改变返回值语义，哪怕忘了改文档，CI 里的 `cargo test` 也会立刻报错提醒你同步更新示例，从根本上避免“文档与代码长期脱节”。
