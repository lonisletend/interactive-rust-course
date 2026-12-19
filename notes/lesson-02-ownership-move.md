# 第 02 课复盘笔记：所有权与移动语义（Ownership & Move）

> 完成日期：2026-12-19 ｜ 阶段一 · 课程 02

---

## 一、核心心智模型（5 条）

1. **所有权三条铁律 + 编译期“记账本”**：每个值在任一时刻只有唯一所有者；编译器在 MIR 数据流分析阶段逐行追踪每个变量的 `有效 / Moved` 状态——Move 之前合法，Move 之后拦截（`E0382`），作用域结尾仅对仍为 `有效` 的变量生成 `Drop` 释放代码，零运行时开销杜绝 Double Free。
2. **默认 Move vs `Copy` vs 显式 `.clone()`**：
   - `=` 与按值传参默认 **Move**（仅复制栈上头信息，堆内存不动）；
   - 纯栈上、无 `Drop` 的轻量类型可实现 **`Copy`**（隐式按位复制，且 `Copy` 与 `Drop` 严格互斥）；
   - 需要独立堆副本时必须显式调用 **`.clone()`**（性能成本一目了然；工程习惯：前面 `.clone()`，最后一次直接 Move）。
3. **条件分支上的静态保守 Move 检查**：所有权检查在编译期按控制流图静态进行，不会去求值运行时 `let` 变量；只要存在一条分支把值 Move 走，汇合点之后编译器即保守禁止再访问该变量。
4. **部分移动（Partial Move）与所有权置换**：移走结构体/元组的单个非 `Copy` 字段后，容器整体不再可用，但未移走的其他字段依然有效；需要从 `&mut` 背后零拷贝取出所有权时，使用 **`std::mem::take`**（原地填默认值）或 **`std::mem::replace`**（原地填指定新值）。
5. **确定性 RAII（`Drop`）**：离开作用域时按声明逆序（LIFO）自动清理资源；禁止手动调用 `x.drop()`（`E0040`），需提前释放时调用标准库函数 `drop(x)` 吃掉所有权。

---

## 二、本次交互答疑关键沉淀

- **编译期失效 vs 运行时执行顺序**：CPU 运行时逐行执行，`println!("{s1}")` 在 `let s2 = s1;` 之前时 `s1` 仍是合法 owner；编译器是在 `let s2 = s1;` 这一行起把内部状态表里的 `s1` 记为 `Moved`。
- **Rust `Drop` vs C++ 析构函数**：同属确定性 RAII，但 Rust 更防呆——被 Move 走的变量不会再触发 `Drop`（无需判空 `nullptr`）、禁止手动 `x.drop()`、且 `Drop` 与 `Copy` 严格互斥。
- **Rust 默认 Move vs C++ 拷贝构造**：C++ `=` 默认走拷贝构造（易隐式深拷贝或漏写导致 Double Free），Rust 反过来默认 Move、显式 `.clone()`。

---

## 三、练习复盘与地道写法对照

4/4 全部测试一次 AC！沉淀 3 条地道写法要点：

- **按值接管参数可加 `mut` 原地修改**：`pub fn uppercase_all(mut items: Vec<String>) -> Vec<String>`，配合 `for item in &mut items { *item = item.to_uppercase(); }` 零额外 `Vec` 分配。
- **方法调用自动借用**（`clippy::needless_borrow`）：`packet.payload.len()` 会自动按 `&self` 借用，无需手写 `(&packet.payload).len()`。
- **直接返回尾表达式**（`clippy::let_and_return`）：`std::mem::take(slot)` 直接作为尾表达式返回，无需先赋给临时变量再返回。

> 同步错题记录已归档至 [notes/mistakes.md](./mistakes.md)（条件分支中的静态保守 Move 检查）。

---

## 四、真实项目源码精读收获（`askoala`）

- **`crates/askoala-plugin-runtime/src/install.rs`（L60–L79）**：
  - `struct Staging(PathBuf)` 实现 `impl Drop for Staging` 自动 `fs::remove_dir_all`，保证安装校验中途任何错误返回都不残留临时目录；
  - 校验通过后将 `Staging` 所有权 Move 进 `Prepared._staging`，把临时目录的清理责任无缝移交给调用方。
- **`crates/askoala-launch/src/desktop.rs`（L195–L212）**：
  - 解析 `.desktop` 分号列表时，每次遇到 `';'` 用 `items.push(std::mem::take(&mut current))` 零拷贝移出字符串并原地复位为空串，循环结束后最后一次直接 `items.push(current)` Move，全程 0 次 `.clone()`。

---

## 五、课后回看要点

- 遇到 `E0382` 时，先问自己三个问题：1) 真的需要转移所有权，还是只需借用 `&T`？2) 能否调整求值/使用顺序？3) 确实需要多份独立数据时再显式 `.clone()`。
- 下一课正式打通另一半核心基石：**第 03 课《借用、引用与切片》**！
