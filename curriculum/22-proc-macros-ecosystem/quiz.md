# 第 22 课概念微测验（供 Skill 交互提问使用，严禁提前展示参考解析）

## 题 1：为什么 Rust 过程宏必须放在独立的 `proc-macro = true` crate 中？

不能像 `macro_rules!` 那样直接在普通业务 `src/lib.rs` 里顺手写一个 `#[proc_macro_derive(...)]` 吗？

> 参考解析：
> **不能**。过程宏本身是**在编译期运行在宿主机上的 Rust 程序**（需要被 `rustc` 编译为动态库并在编译业务 crate 前加载执行）。
> 如果把过程宏和业务代码混在同一个 crate 里，就会产生“先编译谁”的循环依赖；此外在交叉编译场景下，过程宏必须编译成**宿主机（host）架构**，而业务代码编译成**目标机（target）架构**。独立 crate 清晰地分离了编译期插件与目标产物。

---

## 题 2：Derive 宏与 Attribute 宏的核心区别是什么？

什么时候该用 `#[derive(...)]`，什么时候需要 `#[my_attr]`？

> 参考解析：
> - **Derive 宏**只读取结构体/枚举/联合体的定义，**原封不动保留原类型定义，并在其后追加代码**（通常是 `impl Trait for Type`）。它非常适合自动实现接口（`Serialize`、`Debug`、`Error`）。
> - **Attribute 宏**接收属性参数与目标项的完整 TokenStream，**用返回值完全替换原项**，可用于函数、结构体、trait、模块等，因此能做函数包装（如 `#[tokio::main]` 把 `async fn main` 改写成同步 `fn main` 并启动 Runtime）或修改字段结构。

---

## 题 3：Serde 的内部标签 `#[serde(tag = "type")]` 为什么不支持 `Variant(String)` 这类新类型/元组变体？该如何解决？

> 参考解析：
> 内部标签（Internally Tagged）会把 `"type": "Variant"` 作为一个键值对**合并塞进变体载荷所在的 JSON Object 内部**。
> 当变体载荷是结构体（如 `UserLogin { user_id, ip }`）或空单元变体（`SystemShutdown`）时，载荷本身就能表示为 JSON Object；但 `Variant(String)` 的载荷是一个 JSON 字符串字面量，无法往字符串里塞入 `"type"` 键！
> **解决方案**：
> 1. 改用**相邻标签** `#[serde(tag = "type", content = "data")]`，产出 `{"type": "Variant", "data": "..."}`；
> 2. 或者将元组变体改为具名结构体变体 `Variant { value: String }`。

---

## 题 4：`#[serde(try_from = "...")]` 与反序列化后手动写 `cfg.validate()?` 相比有什么设计优势？

> 参考解析：
> `#[serde(try_from = "...")]` 将合法性校验绑定到了类型本身的反序列化入口（遵循 **Parse, don't validate** 原则）：
> 1. 无论该类型是顶层对象，还是深层嵌套在 `Vec<RateLimitRule>`、`HashMap<String, RateLimitRule>` 或大配置结构体内部，校验都会**自动递归触发**，调用方绝不会忘记调用 `.validate()`；
> 2. 只要拿到了 `RateLimitRule` 实例，类型系统就保证它满足所有领域不变量。
