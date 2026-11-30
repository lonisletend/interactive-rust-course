# 第 09 课真实项目源码精读指南

## 检索目标（用于关联的本地 Rust 仓库）

在关联仓库中体会静态抽象与动态抽象的真实选型：
1. 核心抽象 `pub trait` 定义，观察哪些方法提供了默认实现、哪些使用了关联类型（`type Output;`）。
2. 动态分发插件/存储后端（`Box<dyn ...>` / `Arc<dyn ...>` / `&dyn ...`）。
3. 工程化人体工学接口：`impl AsRef<Path>` / `impl AsRef<str>`、`impl Into<String>`、`impl From<...>`。

## 推荐 `rg` 检索模式

```bash
rg -n "^pub trait " --type rust
rg -n "(Box|Arc|&)<dyn |&dyn " --type rust
rg -n "AsRef<(Path|str|\[u8\])>" --type rust
rg -n "impl(<[^>]+>)? From<" --type rust
```

## 黑盒降噪提示

- 如果在 Trait Object 上看到 `Box<dyn MyTrait + Send + Sync>`，告知学习者 `+ Send + Sync` 是第 14 课的跨线程安全标记，今天只关注 `dyn MyTrait` 表达的运行时多态。
- 如果在 Trait 中看到 `async fn`，告知学习者这是第 17 课的异步 Trait 方法（AFIT），今天聚焦普通同步方法与 dyn-compatibility。

## 兜底赏析片段（未关联仓库或无匹配时使用）

**来源：标准库风格的可插拔日志输出器（静态 `AsRef<str>` + 动态 `dyn Write` 协作）**

```rust
use std::io::{self, Write};

pub trait Formatter {
    fn format_line(&self, level: &str, msg: &str) -> String;
}

pub struct PlainFormatter;
impl Formatter for PlainFormatter {
    fn format_line(&self, level: &str, msg: &str) -> String {
        format!("[{level}] {msg}\n")
    }
}

pub struct Logger<'a> {
    formatter: Box<dyn Formatter>,
    sink: &'a mut dyn Write,
}

impl<'a> Logger<'a> {
    pub fn new(formatter: Box<dyn Formatter>, sink: &'a mut dyn Write) -> Self {
        Self { formatter, sink }
    }

    pub fn log(&mut self, level: &str, msg: impl AsRef<str>) -> io::Result<()> {
        let line = self.formatter.format_line(level, msg.as_ref());
        self.sink.write_all(line.as_bytes())
    }
}
```

**解读要点**：
- `Logger` 通过 `Box<dyn Formatter>` 和 `&mut dyn Write` 将“格式化策略”和“输出目标（文件、stdout、内存 `Vec<u8>`）”彻底解耦，测试时可直接传入 `&mut Vec<u8>` 捕获日志！
- `log` 方法的参数 `msg: impl AsRef<str>` 使用静态分发提升调用便利性，调用方传 `"server started"` 或 `format!("port={p}")` 都无需显式 `.as_str()`。
