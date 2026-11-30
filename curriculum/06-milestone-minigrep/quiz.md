# 第 06 课概念微测验（供 Skill 交互提问使用，严禁提前展示参考解析）

## 题 1：为什么 `main.rs` 要尽量薄，把逻辑放进 `lib.rs`？

在 Rust CLI 项目中，相比把所有逻辑直接写在 `src/main.rs`，拆分成 `src/main.rs` + `src/lib.rs` 有哪些实实在在的工程好处？

> 参考解析：
> 1. **集成测试（`tests/*.rs`）只能导入 library crate**，无法直接 `use` binary crate 里的函数；把逻辑放进 `lib.rs` 才能写出干净的端到端逻辑测试。
> 2. **解耦 I/O 与纯逻辑**：`search()` 只操作 `&str`，无需造临时文件就能极快测试；`SearchConfig::parse(&[String])` 不直接依赖进程全局 `env::args()`，轻松覆盖各种异常参数组合。
> 3. **可复用性**：同一个 crate 既能当命令行运行，也能作为库被其他 Rust 代码调用。

---

## 题 2：零拷贝与生命周期直觉

为什么 `search` 的签名中，生命周期 `'a` 标在了 `contents: &'a str` 和返回值 `Vec<MatchLine<'a>>` 上，而没有标在 `query: &str` 上？

```rust
pub fn search<'a>(query: &str, contents: &'a str, mode: CaseMode) -> Vec<MatchLine<'a>>
```

> 参考解析：
> 返回的 `MatchLine.text` 是从 `contents` 切出来的行切片，**绝不会借用 `query`**。如果把 `query` 也标成 `'a`，调用方就必须保证 `query` 活得和搜索结果一样长（即使 `query` 只是个临时拼出来的字符串）。只把 `'a` 绑定到 `contents`，既精准表达了借用来源，又给了调用方最大自由度。

---

## 题 3：为什么 CLI 报错信息要用 `eprintln!` 而不是 `println!`？

如果用户在终端执行 `minigrep foo data.txt > result.txt`，使用 `println!` 打印错误和使用 `eprintln!` 有什么区别？

> 参考解析：
> `>` 只重定向**标准输出（stdout）**。用 `println!` 打报错会把错误信息混进 `result.txt` 里，导致下游管道解析崩溃；用 `eprintln!` 输出到**标准错误（stderr）**，错误信息会直接显示在终端上，同时配合非零 `ExitCode::FAILURE` 通知 Shell/CI 脚本命令执行失败。
