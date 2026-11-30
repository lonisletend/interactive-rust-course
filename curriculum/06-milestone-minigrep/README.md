# 第 06 课：【里程碑实战 1】命令行文本搜索工具（Mini-Grep）

> 预计学习时长：60 分钟 ｜ Rust 2024 Edition ｜ 依赖：纯标准库

## 学习目标

本课是**阶段一综合实战**，把前 5 课学到的表达式、所有权、借用与切片、结构体、枚举与模式匹配串成一个可真正运行的命令行工具：

1. 掌握 Rust 命令行工具最经典的 **“薄 `main.rs` + 厚 `lib.rs`”** 分层架构（让核心逻辑可 100% 单元测试）。
2. 综合运用 `struct` 与 `enum` 建模配置（`SearchConfig`）、匹配结果（`MatchLine`）与错误类型（`SearchError`）。
3. 实践**零拷贝切片返回**：搜索结果 `MatchLine<'a>` 直接借用原始文件内容，不额外复制每一行字符串。
4. 掌握标准库 CLI 参数解析（`std::env::args`）、文件读取（`std::fs::read_to_string`）与标准输出/错误流分离（`println!` vs `eprintln!` + `ExitCode`）。

---

## 工程架构设计（对比其他语言 CLI）

在 Go / Python / Node 中写小型 CLI 时，常常把参数解析、读文件、搜索、打印全揉在 `main()` 里，导致极难单测。地道 Rust 的惯用法是：

```text
src/
├── main.rs    # 只做三件事：收集 env::args -> 调用 lib -> 打印结果或 eprintln! 并返回 ExitCode
└── lib.rs     # 全部业务：Config 解析、零拷贝搜索、文件读取与结构化错误（100% 可单测）
```

### 核心数据建模预览

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaseMode {
    Sensitive,
    Insensitive,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchConfig {
    pub query: String,
    pub file_path: String,
    pub case_mode: CaseMode,
}

/// 零拷贝匹配结果：text 直接切片借用自文件内容
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MatchLine<'a> {
    pub line_number: usize, // 从 1 开始
    pub text: &'a str,
}

#[derive(Debug, PartialEq, Eq)]
pub enum SearchError {
    InvalidArgs(String),
    EmptyQuery,
    Io(String),
}
```

> **提示**：你会在 `MatchLine<'a>` 和 `search<'a>(query: &str, contents: &'a str, ...)` 里第一次见到显式生命周期标注 `'a`。现在只需要直观理解为：**“返回的 `MatchLine` 切片借用自 `contents`，因此它的存活时间不会超过 `contents`”**（第 10 课会深入剖析生命周期规则）。

---

## 动手体验示例

先运行示例程序，体会 `main.rs` 如何保持极简以及 `eprintln!` 与 `ExitCode` 的用法：

```bash
cargo run --manifest-path curriculum/06-milestone-minigrep/examples/Cargo.toml -- --demo
```

完成练习后，你还可以在 `workspace/06-milestone-minigrep` 中真正用自己写的 `minigrep` 去搜本仓库的 `README.md`：

```bash
cargo run --manifest-path workspace/06-milestone-minigrep/Cargo.toml -- -i rust README.md
```

## 延伸参考

- [The Rust Programming Language - Ch.12 An I/O Project: Building a Command Line Program](https://doc.rust-lang.org/stable/book/ch12-00-an-io-project.html)
- [Rust 语言圣经 - 实战：构建一个命令行搜索工具](https://course.rs/basic-practice/intro.html)
