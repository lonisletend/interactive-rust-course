# 第 07 课真实项目源码精读指南

## 检索目标（用于关联的本地 Rust 仓库）

在关联仓库中寻找集合与字符串处理的惯用写法：
1. `HashMap` / `BTreeMap` 的 `.entry(...).or_insert(...)` / `.or_default()` / `.and_modify(...)`。
2. 性能优化场景中的 `Vec::with_capacity(...)` 或 `String::with_capacity(...)`。
3. 基于 `char_indices()` 或 `is_char_boundary()` 的 UTF-8 安全字符串处理。
4. 使用 `PathBuf` / `&Path`（如 `join`、`with_extension`、`strip_prefix`）的跨平台路径代码。

## 推荐 `rg` 检索模式

```bash
rg -n "\.entry\(" --type rust
rg -n "(Vec|String|HashMap)::with_capacity" --type rust
rg -n "char_indices|is_char_boundary" --type rust
rg -n "PathBuf|&Path" --type rust
```

## 黑盒降噪提示

- 如果项目中看到 `FxHashMap`、`AHashMap` 或 `IndexMap`，告诉学习者它们和标准库 `HashMap` 的 API（包括 `Entry`）几乎完全一致，只是换了更快的非加密哈希算法或保留插入顺序。
- 如果看到 `Cow<'a, str>`，先将其视为“可能是 `&str` 也可能是 `String` 的零拷贝优化封装”，第 13 课会深入讲解。

## 兜底赏析片段（未关联仓库或无匹配时使用）

**来源：静态站点生成器 / 构建工具中基于 `PathBuf` 与 `Entry` 的文件索引器**

```rust
use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub struct AssetIndex {
    by_ext: HashMap<String, Vec<PathBuf>>,
}

impl AssetIndex {
    pub fn build(root: &Path, relative_files: &[&str]) -> Self {
        let mut by_ext: HashMap<String, Vec<PathBuf>> = HashMap::new();

        for rel in relative_files {
            let full_path = root.join(rel);
            let ext = full_path
                .extension()
                .and_then(|s| s.to_str())
                .map(str::to_ascii_lowercase)
                .unwrap_or_else(|| String::from("other"));

            by_ext.entry(ext).or_default().push(full_path);
        }

        Self { by_ext }
    }

    pub fn files_for(&self, ext: &str) -> &[PathBuf] {
        self.by_ext.get(ext).map_or(&[], Vec::as_slice)
    }
}
```

**解读要点**：
- `root.join(rel)` 自动适配 Unix `/` 与 Windows `\` 分隔符，避免手写字符串拼接。
- `by_ext.entry(ext).or_default().push(full_path)` 单次哈希定位并按需初始化空 `Vec`，简洁且高效。
- `files_for(&self, ext: &str) -> &[PathBuf]` 直接借用 `&str` 查询 `HashMap<String, _>`，且找不到时返回空切片 `&[]`，调用方无需再额外处理 `Option`。
