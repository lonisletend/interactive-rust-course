# 第 08 课真实项目源码精读指南

## 检索目标（用于关联的本地 Rust 仓库）

在关联仓库中观察库层与应用层的错误处理分层：
1. 使用 `#[derive(Debug, Error)]`（`thiserror`）或手写 `impl std::error::Error` 的领域错误枚举。
2. 业务入口处使用 `anyhow::Result`、`.context(...)` / `.with_context(|| ...)` 串联上下文的写法。
3. 使用 `.ok_or(...)` / `.ok_or_else(|| ...)` 将 `Option` 转换为 `Result` 并配合 `?` 早返回的模式。

## 推荐 `rg` 检索模式

```bash
rg -n "#\[derive\(.*Error" --type rust
rg -n "\.with_context\(" --type rust
rg -n "anyhow::(Result|bail!|ensure!)" --type rust
rg -n "\.ok_or_else\(" --type rust
```

## 黑盒降噪提示

- 如果仓库中见到 `eyre` / `color_eyre` / `miette`，告诉学习者它们是 `anyhow` 的同生态替代品（侧重彩色诊断报告与源码高亮），设计思想完全一致。
- 如果在错误变体上看到 `#[error(transparent)]`，说明它把 `Display` 与 `source()` 原封不动透传给内部错误，常用于包装子模块错误。

## 兜底赏析片段（未关联仓库或无匹配时使用）

**来源：典型 CLI 工具的“核心库（`thiserror`）+ 入口命令（`anyhow`）”双层架构**

```rust
use std::path::{Path, PathBuf};
use thiserror::Error;

// --- 核心库层：精确、可 match 的领域错误 ---
#[derive(Debug, Error)]
pub enum ManifestError {
    #[error("无法读取清单文件 {path}")]
    ReadFailed {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("字段 `{field}` 缺失")]
    MissingField { field: &'static str },
}

pub fn read_manifest(path: &Path) -> Result<String, ManifestError> {
    let raw = std::fs::read_to_string(path).map_err(|source| ManifestError::ReadFailed {
        path: path.to_path_buf(),
        source,
    })?;
    if !raw.contains("name=") {
        return Err(ManifestError::MissingField { field: "name" });
    }
    Ok(raw)
}

// --- 二进制入口层：anyhow 汇聚错误并附带高层上下文 ---
pub fn run_cli(manifest_path: &Path) -> anyhow::Result<()> {
    use anyhow::Context;

    let _content = read_manifest(manifest_path)
        .with_context(|| format!("构建项目前校验清单失败: {}", manifest_path.display()))?;
    Ok(())
}
```

**解读要点**：
- `ReadFailed` 没有简单用 `Io(#[from] io::Error)`，而是通过 `#[source]` 额外携带了出错的 `path: PathBuf`——这样哪怕脱离开上下文，错误消息里也自带文件名！
- `run_cli` 用 `anyhow::Result` 和 `.with_context(...)` 给用户提供可读的顶层任务背景，同时完整保留底层 `ManifestError` 与 `io::Error` 的 `source()` 链。
