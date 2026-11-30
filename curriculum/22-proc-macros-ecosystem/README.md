# 第 22 课：过程宏机制与主流生态实战（Procedural Macros & Serde）

> 预计学习时长：50 分钟 ｜ Rust 2024 Edition ｜ 依赖：`serde`（`derive`）、`serde_json`

## 学习目标

1. 理解过程宏（Procedural Macros）的编译期本质：**输入 `TokenStream`、输出 `TokenStream` 的编译期 Rust 程序**，以及为何它比 `macro_rules!` 更强大。
2. 辨析三类过程宏（**Derive 宏**、**Attribute 宏**、**Function-like 宏**）的调用形态、作用范围与工程常见代表，了解 `syn` / `quote` / `proc-macro2` 工具链定位。
3. 精通主流生态中最核心的过程宏实战——**`serde` 派生宏与属性体系**：字段重命名、别名、默认值、条件跳过、`deny_unknown_fields`、`flatten` 与标签枚举表示法。
4. 学会利用 `#[serde(deserialize_with = "...")]` 与 `#[serde(try_from = "...")]` 在反序列化入口处完成格式转换与领域不变量校验。

---

## 跨语言心智模型对照

| 概念 | Java / C# | Go | Python / TypeScript | Rust (2024) |
| :--- | :--- | :--- | :--- | :--- |
| 序列化实现方式 | 运行期反射（Jackson / Gson）或注解处理器 | 运行期反射 + struct tag（`encoding/json`） | 运行期字典 / 装饰器（Pydantic / class-transformer） | **编译期 Derive 过程宏**（`serde_derive`）直接生成静态零开销解析代码 |
| 切面/代码织入 | 字节码增强 / Spring AOP（运行期代理） | `go generate` 离线生成 `.go` 文件 | 装饰器（运行期包装函数） | **Attribute 过程宏**（如 `#[tokio::main]`、`#[tracing::instrument]`）编译期改写 AST |
| 性能与安全代价 | 运行期反射开销 + 类型错误推迟到运行期 | 反射开销 + struct tag 拼写错误难在编译期发现 | 运行期校验 | **编译期生成特化状态机**，无反射、属性拼写错误直接编译失败 |

---

## 核心概念精讲

### 1. 过程宏是如何工作的？

声明宏（`macro_rules!`）只能按固定模式做局部匹配替换，难以深度解析结构体字段名、类型或属性参数。过程宏则直接把**完整的 Rust 编程能力**带进了编译期：

```text
源码 TokenStream ──▶ [rustc 加载 proc-macro 动态库] ──▶ syn 解析为 AST ──▶ 任意 Rust 逻辑 ──▶ quote! 生成新 TokenStream ──▶ rustc 继续类型检查与编译
```

- 过程宏必须定义在 `Cargo.toml` 声明了 `[lib] proc-macro = true` 的**独立 crate** 中；
- 编译阶段 `rustc` 先将过程宏 crate 编译成宿主机动态库，再在编译业务代码时加载执行；
- 编写过程宏的“黄金三件套”：
  - **`syn`**：把原始 `TokenStream` 解析为结构化的 Rust AST（如 `DeriveInput`、`ItemFn`）；
  - **`quote`**：用类似准引用语法 `quote! { impl Serialize for #name { ... } }` 拼接输出代码；
  - **`proc-macro2`**：让 `syn` 和 `quote` 能在普通单元测试中脱离编译器运行。

### 2. 三类过程宏全景图

| 类型 | 语法示例 | 作用方式 | 生态经典代表 |
| :--- | :--- | :--- | :--- |
| **Derive 宏** | `#[derive(Serialize, Deserialize)]` | 读取结构体/枚举定义，**只追加**新代码（通常是 `impl` 块），可配辅助属性 `#[serde(...)]` | `serde`、`thiserror`、`clap` |
| **Attribute 宏** | `#[tokio::main]`、`#[tracing::instrument]` | 接收属性参数 + 目标项，**可替换/重写**整个函数、结构体或模块 | `tokio`、`tracing`、`async-trait` |
| **Function-like 宏** | `sqlx::query!("SELECT ...")` | 类似函数调用 `foo!(...)`，可解析任意自定义 DSL 甚至连接编译期检查 | `sqlx`、`html!`、`regex!` |

> **工程建议**：95% 的日常 Rust 开发者主要是**高效驾驭**成熟生态的过程宏（`serde`/`clap`/`thiserror`/`tokio`），仅在团队需要跨项目消除大量结构化样板代码时，才自己新建 `proc-macro` crate。

### 3. `serde` 过程宏属性工程实战

`serde` 是 Rust 生态的过程宏典范：`#[derive(Serialize, Deserialize)]` 负责生成状态机代码，而 `#[serde(...)]` 是它的**辅助属性（Helper Attributes）**。

#### (1) 容器级与字段级高频属性
- **命名风格统一**：`#[serde(rename_all = "camelCase")]`（常用值：`"camelCase"`、`"snake_case"`、`"kebab-case"`、`"SCREAMING_SNAKE_CASE"`）。
- **单字段重命名与向后兼容别名**：`#[serde(rename = "id", alias = "user_id")]`（序列化用 `"id"`，反序列化同时接受 `"id"` 和 `"user_id"`）。
- **默认值**：`#[serde(default)]` 使用 `Default::default()`；`#[serde(default = "default_port")]` 调用自定义函数。
- **条件省略字段**：`#[serde(skip_serializing_if = "Option::is_none")]` 避免输出一堆 `"token": null`。
- **严格校验未知字段**：`#[serde(deny_unknown_fields)]` 防止配置文件拼错字段名却被静默忽略。
- **透传扩展字段**：`#[serde(flatten)] extra: BTreeMap<String, serde_json::Value>` 把未显式声明的键值对收集起来。

#### (2) 枚举的 4 种 JSON 表示方式
1. **外部标签（默认）**：`{"UserLogin": {"user_id": 1}}`
2. **内部标签**：`#[serde(tag = "type")]` -> `{"type": "UserLogin", "user_id": 1}`（REST/Webhook JSON 协议最常用！）
3. **相邻标签**：`#[serde(tag = "type", content = "data")]` -> `{"type": "UserLogin", "data": {"user_id": 1}}`（支持元组变体与原生类型载荷！）
4. **无标签**：`#[serde(untagged)]` -> 按声明顺序依次尝试反序列化，无额外标签字段。

#### (3) 在反序列化入口守住领域不变量
- **`#[serde(deserialize_with = "fn_path")]`**：定制单个字段的反序列化逻辑（如把逗号分隔字符串解析为 `Vec<String>`、把时间戳转为强类型）。
- **`#[serde(try_from = "RawType")]`**：先反序列化成宽松的中间 DTO `RawType`，再自动调用 `TryFrom<RawType>` 做业务校验！一旦校验失败，`serde_json::from_str` 直接返回错误——**非法领域对象根本无法被反序列化出来**。

---

## 常见坑点速查

1. **内部标签 `#[serde(tag = "...")]` 不能直接用于元组变体**：例如 `#[serde(tag = "kind")] enum Msg { Text(String) }` 在序列化时会运行期报错（无法把纯字符串和 `"kind"` 合并成一个 JSON Object）。需要带原生值变体时，改用相邻标签 `#[serde(tag = "kind", content = "value")]`。
2. **`#[serde(default)]` 与 `Option<T>`**：在结构体上写 `#[serde(skip_serializing_if = "Option::is_none")]` 时，`Option<T>` 反序列化默认就允许缺省为 `None`；但如果你同时对结构体或自定义字段使用了某些组合属性，显式标 `#[serde(default)]` 更清晰明确。
3. **`#[serde(deny_unknown_fields)]` 与 `#[serde(flatten)]` 不兼容**：两者语义冲突，放在同一结构体上会导致反序列化异常。
4. **过度依赖过程宏导致编译变慢**：每个过程宏 crate 都依赖 `syn`/`quote` 且需要在编译期执行代码生成；只启用真正需要的 feature（如 `serde` 的 `derive`），能用普通 trait/泛型的地方别强上过程宏。

---

## 动手体验示例

```bash
cargo run --manifest-path curriculum/22-proc-macros-ecosystem/examples/Cargo.toml
```

体验 `serde` 常用属性组合、内部/相邻标签枚举、`deserialize_with`、`try_from` 领域校验与 `flatten` 扩展字段。

## 延伸参考

- [The Rust Reference - Procedural Macros](https://doc.rust-lang.org/reference/procedural-macros.html)
- [Serde 官方文档：Attributes 与 Enum Representations](https://serde.rs/attributes.html)
- [David Tolnay - proc-macro-workshop](https://github.com/dtolnay/proc-macro-workshop)
