# 第 11 课真实项目源码精读指南

## 检索目标（用于关联的本地 Rust 仓库）

在关联仓库中观察地道的函数式风格与零成本迭代管道：
1. 自定义结构体实现 `impl Iterator for ...`（词法扫描器、分页器、流式解码器等）。
2. 长链惰性适配器（`.filter_map()` / `.flat_map()` / `.enumerate()` / `.windows()`）。
3. 使用 `.collect::<Result<Vec<_>, _>>()` 或 `.try_fold(...)` 在迭代器中传播错误。
4. 接收 `Fn` / `FnMut` / `FnOnce` 泛型回调的高阶函数。

## 推荐 `rg` 检索模式

```bash
rg -n "impl(<[^>]+>)? Iterator for " --type rust
rg -n "\.(filter_map|flat_map|try_fold)\(" --type rust
rg -n "collect::<Result<" --type rust
rg -n "Fn(Mut|Once)?\(" --type rust
```

## 黑盒降噪提示

- 如果在迭代器链上看到 `.into_par_iter()`，说明项目引入了 `rayon` 数据并行库，它的 API 与标准库 `Iterator` 几乎一致，底层自动拆分给多线程执行。
- 如果看到 `Stream` / `StreamExt`，告知学习者那是异步版的 `Iterator`，将在阶段四（第 17–19 课）学习。

## 兜底赏析片段（未关联仓库或无匹配时使用）

**来源：配置文件注释过滤 + 分批校验的零中间分配管道（自定义 `Iterator` + `collect::<Result<_, _>>`）**

```rust
/// 将文本按非空行产出 `(行号, 行内容)`，自动跳过空行与 `#` 注释
pub struct ActiveLines<'a> {
    inner: std::iter::Enumerate<std::str::Lines<'a>>,
}

impl<'a> ActiveLines<'a> {
    pub fn new(src: &'a str) -> Self {
        Self {
            inner: src.lines().enumerate(),
        }
    }
}

impl<'a> Iterator for ActiveLines<'a> {
    type Item = (usize, &'a str);

    fn next(&mut self) -> Option<Self::Item> {
        for (idx, raw) in self.inner.by_ref() {
            let trimmed = raw.trim();
            if !trimmed.is_empty() && !trimmed.starts_with('#') {
                return Some((idx + 1, trimmed));
            }
        }
        None
    }
}

pub fn parse_ports(src: &str) -> Result<Vec<u16>, String> {
    ActiveLines::new(src)
        .map(|(line_no, text)| {
            text.parse::<u16>()
                .map_err(|_| format!("line {line_no}: invalid port '{text}'"))
        })
        .collect()
}
```

**解读要点**：
- `ActiveLines` 封装了 `Enumerate<Lines<'a>>`，实现 `Iterator` 后可直接复用 `.map()`、`.take()`、`.collect()` 等所有标准库方法。
- `parse_ports` 整个过程没有任何中间 `Vec<&str>` 分配，遇到第一个非法端口即短路返回带精确行号的错误。
