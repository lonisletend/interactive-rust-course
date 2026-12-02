# 第 01 课复盘笔记：工具链、Cargo 与表达式思维

> 完成日期：2026-12-03 ｜ 阶段一 · 课程 01

---

## 一、核心心智模型（5 条）

1. **默认不可变 + Shadowing（遮蔽）**：Shadowing 不是原地改写旧内存，而是创建全新的同名绑定；因此既能在右边使用原值计算、改变类型，又不会破坏外层作用域原值，也无需开 `mut` 到处改。
2. **表达式进阶：`loop` 带值返回与循环标签**：只有 `loop` 支持 `break value;` 返回值（因为编译器确定它不会 0 次执行）；带单引号前缀的标签（如 `'search: loop`、`'expand: for`）可精准跳出指定层级循环且无需额外布尔标志位。
3. **显式溢出语义替代隐式行为**：普通 `+`/`-`/`*` 在 Debug 模式下 panic、Release 模式下默认二补码回绕；生产代码应按语义显式选用 `checked_*`（返回 `Option`）、`saturating_*`（饱和封顶/兜底）、`wrapping_*`（显式模回绕）或 `overflowing_*`（返回 `(值, 是否溢出)`）。
4. **`&` 在值位置与模式位置的对称性**：表达式/传参中 `&x` 是加引用（`T -> &T`），绑定/模式位置（如 `for &n in nums`）中 `&n` 是剥离引用（`&T -> T`）；底层内存表示与 C 指针一致，但由编译器静态保证非空、不悬空、无数据竞争。
5. **`&'static str` 与 `Option<T>`**：字符串字面量常驻可执行文件只读区，类型为 `&'static str`；`Option<T>`（`Some(val)` / `None`）在编译期替代 `null`，必须用 `{:?}` Debug 格式打印。

---

## 二、本次交互答疑关键沉淀

- **`&'static str`**：`'static` 表示活得和整个程序一样长；当函数入参没有引用时，返回静态字符串字面量需标注 `-> &'static str`，向编译器承诺绝不产生悬空引用，且零堆分配。
- **单引号前缀 `'`**：Rust 特有语法记号，仅用于**生命周期**（`'static`、`'a`）和**循环/块标签**（`'outer`、`'search`），避免与普通标识符/关键字冲突。
- **`{}` vs `{:?}`**：`{}`（`Display`）用于面向用户的无歧义展示；`Option`、元组、数组等复合类型需用 `{:?}`（`Debug`）或 `{:#?}` 打印。
- **Rust `&`/`*` vs C 指针**：底层同为地址且零开销，但 Rust 禁止 `NULL`、禁止指针算术、强制借用规则、成员访问统一用 `.` 自动解引用。

---

## 三、练习复盘与地道写法对照

4/4 全部测试一次 AC！沉淀 3 条 Clippy 地道写法升级：

- **区间包含判断**（`clippy::manual_range_contains`）：
  - 用 `(90..=100).contains(&score)` / `!(0..=100).contains(&score)` 替代手写 `score > 100 || score < 0`。
- **迭代器替代下标循环**（`clippy::needless_range_loop`）：
  - 用 `for &n in nums` 替代 `for i in 0..nums.len() { nums[i] }`；
  - 二维遍历用双层 `for (r, row) in matrix.iter().enumerate()` + `for (c, &val) in row.iter().enumerate()`，更简洁且消除每次下标边界检查。
- **尾表达式直接返回 `loop`**：
  - 函数末尾可直接把 `loop { ... break curr; }` 作为尾表达式返回，无需再赋给临时变量 `result`。

---

## 四、真实项目源码精读收获（`askoala`）

- **`Cargo.toml`（L20–L24）**：工业级 Workspace 统一配置 `edition = "2024"`、`rust-version = "1.92"` 与 `[workspace.lints]`。
- **`crates/askoala-plugin-runtime/src/external.rs`（L850–L855）**：插件崩溃指数退避计算，组合使用 `u32::try_from` 安全转换 + `2_u32.saturating_pow(exponent)` + `Duration::checked_mul`，层层防溢出。
- **`crates/askoala-quicklinks/src/link.rs`（L121–L131）**：FNV-1a 内容哈希使用 `u64::from(byte)` 无损扩宽 + `.wrapping_mul(...)` 显式模回绕（避免 Debug 模式 panic）。
- **`crates/askoala-launch/src/index.rs`（L201–L216）**：中文多音字拼音笛卡尔积展开中，使用 `'expand: for` 在达到 `MAX_PINYIN_VARIANTS` 上限时精准跳出中间两层循环，同时保留最外层循环把后续汉字拼完整。

---

## 五、课后回看要点

- 下次写数值转换优先考虑 `From` / `TryFrom`，写边界/计数/哈希运算主动选用 `checked_*` / `saturating_*` / `wrapping_*`。
- 下次写遍历切片时养成直接用 `for &x in slice` 或 `.iter().enumerate()` 的肌肉记忆。
- 带着今天打通的 `&` / `*` 直觉，下一课正式进入 Rust 的核心灵魂：**第 02 课《所有权与移动语义》**！
