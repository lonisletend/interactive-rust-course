# 第 06 课真实项目源码精读指南

## 检索目标（用于关联的本地 Rust 仓库）

在关联仓库中（尤其是带二进制入口的 crate）查找：
1. `src/main.rs` 与 `src/lib.rs` 的职责划分边界。
2. CLI 参数/配置结构体如何做校验，以及错误如何输出到 `stderr` / 返回 `ExitCode`。
3. 文本/数据扫描函数如何尽量借用输入切片而非满屏 `.clone()`。

## 推荐 `rg` 检索模式

```bash
rg -n "fn main\(" --type rust
rg -n "ExitCode|process::exit|eprintln!" --type rust
rg -n "fs::read_to_string" --type rust
```

## 黑盒降噪提示

- 真实 Rust CLI 项目常用 `clap`（通过 `#[derive(Parser)]`）解析参数、用 `anyhow::Result` 统一返回错误。请向学习者说明：“这些生态 crate 会分别在第 08 课和第 22 课系统学，本课先看它的分层骨架——`main` 依然只做极薄的入口胶水！”

## 兜底赏析片段（未关联仓库或无匹配时使用）

**来源：`ripgrep` / 标准 Rust CLI 项目的薄 `main` 入口范式**

```rust
use std::process::ExitCode;

fn main() -> ExitCode {
    match try_main() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}

fn try_main() -> Result<(), String> {
    // 真正的初始化与执行逻辑放这里，可以顺畅使用 `?` 传播错误
    Ok(())
}
```

**解读要点**：
- 把实际逻辑下沉到返回 `Result` 的 `try_main()`，外层 `main()` 统一格式化错误到 `stderr` 并映射退出码，这是工业级 Rust CLI 最干净的入口模式。
