# 第 07 课概念微测验（供 Skill 交互提问使用，严禁提前展示参考解析）

## 题 1：UTF-8 字符串的 `len()` 与切片风险

下面代码的输出是什么？如果把最后一行取消注释，会发生什么（编译错误还是运行时 panic）？

```rust
fn main() {
    let s = "Rust语言";
    println!("len = {}, chars = {}", s.len(), s.chars().count());
    // let sub = &s[..5];
}
```

> 参考解析：
> 输出是 `len = 10, chars = 6`（`"Rust"` 占 4 字节，两个汉字各占 3 字节，共 10 字节、6 个 Unicode 标量值）。
> 取消注释 `&s[..5]` **能通过编译，但会在运行时 panic**（`byte index 5 is not a char boundary; it is inside '语' (bytes 4..7)`）。按字符截断必须使用 `char_indices()` 或检查 `is_char_boundary()`。

---

## 题 2：为什么持有 `Vec` 元素引用时不能 `push`？

下面代码为什么无法通过编译（`E0502`）？即使我们事先用了 `Vec::with_capacity(100)`，它能编译通过吗？

```rust
let mut v = Vec::with_capacity(100);
v.push(1);
let first = &v[0];
v.push(2);
println!("{first}");
```

> 参考解析：
> **不能通过编译**，即使 `with_capacity(100)` 在运行时不会真的重新分配！
> 原因在于借用检查器只依据类型签名而非运行时容量做静态分析：`v.push(2)` 需要 `&mut v`，而 `first` 仍持有对 `v` 的不可变借用 `&v`，两者生命周期重叠，违反“共享不可变、可变不共享”原则——因为一般而言 `push` 可能导致扩容、迁移堆内存并使旧引用悬垂。

---

## 题 3：`HashMap<String, usize>` 查询时是否必须构造 `String`？

假设有 `let map: HashMap<String, usize> = ...;`，下面哪种写法更好，为什么？

```rust
// 写法 A
let a = map.get(&String::from("rust"));
// 写法 B
let b = map.get("rust");
```

> 参考解析：
> **写法 B 明显更好**。写法 A 为了做一次查询额外在堆上分配并释放了一个临时 `String`；写法 B 利用了 `HashMap::get<Q: ?Sized>(&self, k: &Q) where K: Borrow<Q>, Q: Hash + Eq` 的泛型签名与 `String: Borrow<str>` 实现，零分配直接用 `&str` 完成查找。

---

## 题 4：为什么 Rust 需要独立的 `PathBuf`/`OsString`，而不是直接用 `String`？

在 Linux 和 Windows 上，文件路径为什么不能安全地一律用 `String` 表示？如果需要把一个 `Path` 打印到日志里，推荐调用哪个方法？

> 参考解析：
> Rust 的 `String` 强制要求内部字节是合法 UTF-8，但 Unix 文件名可以是任意不含 `\0` 和 `/` 的字节序列，Windows 路径是可能包含非配对代理项的 UTF-16（WTF-16）。如果强行用 `String` 表示路径，遇到非 UTF-8 文件名就会导致无法打开文件。
> 因此 Rust 用 `OsString`/`PathBuf` 保留原生路径字节；打印日志时推荐调用 `path.display()`（它实现了 `Display`，对非法字节安全替换为替换符且不 panic），仅在确实需要 UTF-8 字符串业务处理时调用 `path.to_str()`（返回 `Option<&str>`）。
