# 第 07 课：集合类型与字符串深潜（Collections & Strings）

> 预计学习时长：45 分钟 ｜ Rust 2024 Edition ｜ 依赖：纯标准库

## 学习目标

1. 理解 `Vec<T>` 的堆内存布局、容量增长策略（`with_capacity`）以及扩容为何会使指向元素的引用失效。
2. 熟练使用 `HashMap<K, V>` 与惯用的 **`Entry` API**，写出单次哈希查找、无借用冲突的高性能代码。
3. 彻底掌握 `String` / `&str` 的 UTF-8 编码本质，分清**字节（byte）**与**Unicode 标量值（`char`）**，避免切片 panic 陷阱。
4. 明确 `String`/`&str`、`OsString`/`&OsStr`、`PathBuf`/`&Path` 的分工，写出跨平台安全的路径处理代码。

---

## 跨语言心智模型对照

| 概念 | C++ | Go | Java / Python | Rust (2024) |
| :--- | :--- | :--- | :--- | :--- |
| 动态数组 | `std::vector<T>` | `[]T`（slice） | `ArrayList` / `list` | `Vec<T>`（借用视图为 `&[T]`），扩容失效由借用检查器在**编译期拦截** |
| 哈希表插入/更新 | `unordered_map`（`operator[]` 隐式构造） | `map[k]++`（零值默认） | `computeIfAbsent` / `defaultdict` | **`HashMap::entry(k)`**（`or_insert` / `and_modify` 单次查表，无额外分配） |
| 字符串与下标 | `std::string`（字节数组，不保证 UTF-8） | `string`（不可变 UTF-8 字节，`s[i]` 返回 `byte`） | UTF-16 (`String`) / 码点 (`str`) | **`String` / `&str` 严格保证合法 UTF-8**；禁止 `s[i]`，需显式选 `.bytes()` 或 `.chars()` |
| 文件路径 | `std::filesystem::path` | `filepath`（基于 `string`） | `Path` / `pathlib.Path` | **`PathBuf` / `&Path`**（底层基于 `OsStr`，容忍非 UTF-8 操作系统文件名） |

---

## 核心概念精讲

### 1. `Vec<T>`：扩容策略与安全访问

`Vec<T>` 在栈上只占 3 个字（`ptr`, `len`, `cap`），元素连续存放在堆上：
- **提前预分配**：如果大概知道元素数量，优先用 `Vec::with_capacity(n)`，避免反复重新分配和拷贝。
- **下标访问 vs 安全访问**：
  - `v[i]`：越界直接 `panic!`（适合已证明不变量或原型阶段）。
  - `v.get(i)`：返回 `Option<&T>`，永远不 panic，生产代码首选。
- **为什么持有 `&v[0]` 时不能 `v.push(...)`？**
  因为 `push` 可能导致容量不足而重新分配一块更大的堆内存并释放旧内存，旧引用 `&v[0]` 会变成悬垂指针。C++ 允许你写出这个未定义行为，而 Rust 在编译期报 `E0502` 直接阻止！

### 2. `HashMap<K, V>` 与 `Entry` API

很多初学者从 Go/Python 转来，会习惯写成“先查再改再插”：

```rust
// ❌ 低效且啰嗦：最多触发两次哈希查找，且容易遇到借用冲突
if let Some(count) = map.get_mut(&key) {
    *count += 1;
} else {
    map.insert(key, 1);
}

// ✅ 地道 Rust：Entry API，只做一次哈希查找
*map.entry(key).or_insert(0) += 1;

// ✅ 需要区分“已存在更新”与“首次插入”时：
map.entry(key)
    .and_modify(|v| *v += 1)
    .or_insert(1);
```

**小技巧（`Borrow` Trait 查询）**：对于 `HashMap<String, usize>`，查询时直接写 `map.get("hello")` 即可，**不需要**临时构造 `String::from("hello")`。因为 `String: Borrow<str>`，标准库允许直接用 `&str` 查找。

### 3. `String` / `&str` 与 UTF-8 字节 vs 字符陷阱

Rust 字符串底层是**严格合法的 UTF-8 字节序列**（`Vec<u8>` 的封装）：
- ASCII 字符占 1 字节；常见汉字（如 `'中'`）占 3 字节；Emoji（如 `'🦀'`）占 4 字节。
- `s.len()` 返回的是**字节数**，而不是字符数！`"Rust🦀".len() == 8`，而 `"Rust🦀".chars().count() == 5`。
- **为什么禁止 `s[0]`？** 因为按字节下标可能只切出汉字的 1/3，而按字符下标需要 `O(n)` 遍历，Rust 拒绝提供“看似 O(1) 实则 O(n)”或“返回半个字符”的误导性 API。
- **安全遍历与切片**：
  - 按 Unicode 标量值遍历：`s.chars()`
  - 获取每个字符的起始字节偏移：`s.char_indices()`（安全截断字符串切片的神器！）
  - 判断某字节偏移是否是字符边界：`s.is_char_boundary(idx)`

### 4. `OsString`/`&OsStr` 与 `PathBuf`/`&Path`

Windows 路径底层是可能含孤立代理项的 WTF-16，Unix 路径是任意非零字节序列——操作系统里的文件名**并不总是合法 UTF-8**。因此 Rust 在所有权/借用成对体系下设计了三组字符串类型：

| 所有权（堆分配、可修改） | 借用切片（只读视图） | 语义保证 |
| :--- | :--- | :--- |
| `String` | `&str` | 严格合法的 UTF-8 文本 |
| `OsString` | `&OsStr` | 操作系统原生字符串（环境变量、命令行参数、文件名） |
| `PathBuf` | `&Path` | 封装了 `OsString`/`&OsStr`，附加路径拼接（`join`）、扩展名（`extension`）等跨平台操作 |

常用转换：`path.to_str()` 返回 `Option<&str>`（若非合法 UTF-8 则为 `None`）；仅用于日志打印时，用 `path.display()`（对非法字节安全替换为 ``，永不 panic）。

---

## 常见坑点速查

1. **直接用字节索引切片中文/Emoji 字符串**：`&"你好"[0..2]` 会直接运行时 **panic**（byte index 2 is not a char boundary）。截断字符串务必使用 `char_indices()` 或 `floor_char_boundary` 思路。
2. **用 `format!("{dir}/{file}")` 拼接路径**：在 Windows 与尾部斜杠处理上容易出错，应使用 `Path::new(dir).join(file)`。
3. **在循环里反复 `.entry(k.to_string())` 造成多余分配**：如果大多数时候 key 已存在，可先 `if let Some(v) = map.get_mut(k)`，未命中再 `map.insert(k.to_string(), ...)`，避免热路径无谓克隆 `String`。

---

## 动手体验示例

```bash
cargo run --manifest-path curriculum/07-collections-strings/examples/Cargo.toml
```

体验 `Vec` 扩容观察、`HashMap` `Entry` API、UTF-8 字节与字符差异、`char_indices` 安全截断以及 `PathBuf` 跨平台操作。你也可以取消注释代码中的 `[反例]`，亲眼看看编译器的报错信息。

## 延伸参考

- [The Rust Programming Language - Ch.8 Common Collections](https://doc.rust-lang.org/stable/book/ch08-00-common-collections.html)
- [std::collections 模块文档（含时间复杂度对照表）](https://doc.rust-lang.org/std/collections/index.html)
- [std::path::PathBuf 文档](https://doc.rust-lang.org/std/path/struct.PathBuf.html)
