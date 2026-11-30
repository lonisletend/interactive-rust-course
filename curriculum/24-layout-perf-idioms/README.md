# 第 24 课：内存布局、性能调优与地道 Rust 清单（Memory Layout, Performance & Effective Rust）

> 预计学习时长：50 分钟 ｜ Rust 2024 Edition ｜ 依赖：纯标准库

## 学习目标

1. 掌握 Rust 类型内存布局的核心机制：字段对齐（Alignment）、填充字节（Padding）、`size_of` / `align_of` / `offset_of!`、`#[repr(Rust)]` 自动重排与 `#[repr(C)]` 手动排布优化。
2. 学会识别并消除常见堆分配浪费：使用 `Vec::with_capacity`、缓冲区复用、`Cow<'a, str>` 零拷贝与冷路径大枚举变体装箱（`Box`）。
3. 掌握 `[profile.release]` 核心编译调优选项（`lto`、`codegen-units`、`panic = "abort"`、`strip`）以及微基准测试的防陷阱思维（`--release` + `std::hint::black_box`）。
4. 沉淀全课程收官的 **Effective Rust 地道实践与反模式清单**，把“能编译”升级为“高性能、可维护、惯用的生产级 Rust”。

---

## 跨语言心智模型对照

| 概念 | Java / Go / Python | C / C++ | Rust (2024) |
| :--- | :--- | :--- | :--- |
| 结构体字段排布 | JVM 可重排对象头+字段；Go 按声明顺序排布（需手动重排减 padding） | 严格按声明顺序排布（`struct` 顺序不佳会浪费内存） | **默认 `#[repr(Rust)]` 由编译器自动重排优化空间**；跨 FFI/固定布局时用 `#[repr(C)]` 并按对齐降序排列 |
| 零拷贝借用 | 字符串切分/清洗常伴随隐式分配或依赖 GC 存活 | 指针+长度容易悬垂或越界 | 借用切片 `&str` / `&[T]` 与 `Cow<'a, str>`：**编译期保证零拷贝且内存安全** |
| 性能与编译档位 | JIT 预热或统一编译参数 | `-O0` vs `-O2/-O3/-flto` | `cargo build`（Debug）比 `--release` 慢 **10x–100x**；生产发布通过 `[profile.release]` 精细调优 |

---

## 核心概念精讲

### 1. 内存对齐、Padding 与结构体/枚举瘦身

CPU 读取多字节数据时要求地址按其对齐值（Alignment）对齐（如 `u64` 需 8 字节对齐、`u32` 需 4 字节对齐），结构体总大小也必须是其最大字段对齐值的整数倍。

- **`#[repr(Rust)]`（默认）**：编译器可自由重排字段顺序，并结合 **Niche Optimization**（如 `Option<NonZeroU64>` 仍占 8 字节）压缩内存。
- **`#[repr(C)]`**：严格按源码声明顺序排布，**字段顺序直接决定内存占用**！
  ```rust
  #[repr(C)]
  struct Bad { a: u8, b: u64, c: u8 }   // 1 + 7(pad) + 8 + 1 + 7(pad) = 24 字节！

  #[repr(C)]
  struct Good { b: u64, a: u8, c: u8 }  // 8 + 1 + 1 + 6(pad) = 16 字节（立省 33%）
  ```
- **大枚举变体瘦身**：`enum` 的大小由**最大变体**决定。如果一个高频枚举里有一个极少出现的 1KB 变体，所有小变体都会被迫白白占 1KB！把冷路径大变体包一层 `Box<[u8; 1024]>`，立刻把整个枚举从 1032 字节压回 ~24 字节（Clippy 也会用 `large_enum_variant` 提醒你）。

### 2. 减少堆分配与零拷贝技巧

在系统编程里，**减少不必要的堆分配（`malloc`/`free`）与提高 CPU 缓存局部性**往往比微调语法带来更大收益：

1. **预分配容量**：已知或可估算长度时用 `Vec::with_capacity(n)` / `String::with_capacity(n)` / `HashMap::with_capacity(n)`，避免反复翻倍扩容和内存拷贝。
2. **复用缓冲区**：循环内处理每一行/每一帧时，把 `String` 或 `Vec<u8>` 提到循环外，每次迭代只调用 `.clear()`（清空长度但**保留已分配容量**）。
3. **`Cow<'a, str>`（Clone-on-Write）**：当 90% 的输入无需修改、仅 10% 需要转义或归一化时，返回 `Cow<'a, str>`——无需修改直接零拷贝返回 `Cow::Borrowed(input)`，确需改写时才分配 `Cow::Owned(String)`。
4. **切片零拷贝解析**：解析日志/协议时，优先产出 `Vec<(&'a str, &'a str)>`（直接借用原始输入缓冲区），而不是把每个词都 `.to_string()` 拷贝一遍。

### 3. Release Profile 编译调优

在 `Cargo.toml` 中配置 `[profile.release]`（通常只在最终二进制 crate 的根 `Cargo.toml` 设置）：

```toml
[profile.release]
opt-level = 3         # 最高运行期优化（若追求极小体积可用 "z" 或 "s"）
lto = "thin"          # 跨 crate 链接时优化（"thin" 编译快且接近 "fat"/true 的收益）
codegen-units = 1     # 减少并行代码生成单元，给 LLVM 更大全局内联优化视野
panic = "abort"       # 省去栈展开表，减小体积并略微提速（注意：此时 catch_unwind 失效）
strip = "symbols"     # 剥离发布二进制中的符号表，显著缩小体积
```

### 4. 基准测试核心纪律

1. **永远在 `--release` 下测性能**：Debug 模式开启了溢出检查且关闭了内联/向量化，测出的数据毫无意义。
2. **必须使用 `std::hint::black_box`**：编译器极其擅长把“结果未被使用”或“输入是编译期常量”的循环直接删成 0 纳秒！用 `black_box(input)` 阻止常量折叠，用 `black_box(output)` 阻止死代码消除。
3. **先剖析（Profile）再优化**：工程中用 `criterion` 做带统计置信区间的基准测试，用 `cargo flamegraph` / `perf` 定位真正的热点函数。

### 5. Effective Rust 全课程收官清单（核心反模式速查）

| 反模式（尽量避免） | 地道 Rust 实践 |
| :--- | :--- |
| 函数参数接收 `&String`、`&Vec<T>`、`&PathBuf` | 改为 `&str`、`&[T]`、`&Path`（或 `impl AsRef<Path>`），兼容切片且零额外分配 |
| 遇到借用报错就无脑 `.clone()` | 先审视生命周期、能否借用切片、`std::mem::take` 置换或重构数据流 |
| `opt.unwrap_or(String::from("fallback"))` | 改用 `opt.unwrap_or_else(\|\| ...)`，避免热路径白白分配堆内存 |
| 大型 `enum` 内联超大冷路径变体 | 用 `Box<LargePayload>` 装箱冷变体，降低全量内存占用与拷贝成本 |
| 循环内反复 `format!` / `Vec::new()` | 提出缓冲区 `.clear()` 复用，或使用 `write!(&mut buf, ...)` 直接写入 |
| 在 Debug 模式下吐槽 Rust “不够快” | 永远 `cargo run --release` / `cargo test --release` 验证真实性能 |

---

## 动手体验示例

```bash
cargo run --release --manifest-path curriculum/24-layout-perf-idioms/examples/Cargo.toml
```

对比 `#[repr(C)]` 字段重排前后的 `size_of` / `offset_of!`、大枚举装箱瘦身、`Cow<str>` 零拷贝、`Vec::with_capacity` 扩容次数差异，以及 `black_box` 计时示例。

## 延伸参考

- [The Rust Performance Book](https://nnethercote.github.io/perf-book/)
- [Effective Rust（35 条深度实践建议）](https://www.lurklurk.org/effective-rust/)
- [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)
