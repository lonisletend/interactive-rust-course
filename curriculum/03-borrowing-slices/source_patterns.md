# 第 03 课真实项目源码精读指南

## 检索目标（用于关联的本地 Rust 仓库）

在关联仓库中寻找**零拷贝切片解析**与**安全可变借用拆分**的真实案例：
1. 函数签名接收 `&str` 或 `&[u8]`/`&[T]`，并返回输入切片的子切片（如解析 HTTP header、路径、协议帧、CLI 参数）。
2. 使用 `split_once`、`strip_prefix`、`split_at_mut` 等标准库切片方法。
3. 结构体拆分字段借用或避免不必要的 `.to_string()` / `.to_vec()` 分配。

## 推荐 `rg` 检索模式

```bash
rg -n "fn .*\(.*:\s*&str\).*->.*&str" --type rust
rg -n "\.(split_once|strip_prefix|strip_suffix|split_at_mut)\(" --type rust
rg -n "&mut \[" --type rust
```

## 黑盒降噪提示

- 如果真实代码中返回切片的签名带有显式生命周期 `'a`（如 `fn parse<'a>(input: &'a str) -> &'a str`），告知学习者：“`'a` 是用来告诉编译器输出切片借用自哪个输入参数的，第 10 课会深入讲，今天先直观理解为‘返回值活得不超过输入’。”

## 兜底赏析片段（未关联仓库或无匹配时使用）

**来源：HTTP 请求行零拷贝解析（典型生产级 `&str` 切片用法）**

```rust
/// 从类似 "GET /api/v1/health HTTP/1.1" 的请求行零拷贝提取 (method, path, version)
pub fn parse_request_line(line: &str) -> Option<(&str, &str, &str)> {
    let line = line.trim_end_matches(['\r', '\n']);
    let (method, rest) = line.split_once(' ')?;
    let (path, version) = rest.split_once(' ')?;
    if method.is_empty() || path.is_empty() || version.is_empty() {
        return None;
    }
    Some((method, path, version))
}
```

**解读要点**：
- 整个解析过程**零堆内存分配（0 malloc）**：返回的三个 `&str` 只是指向原 `line` 缓冲区的三对 `(ptr, len)` 胖指针。
- 对比 Java/Go/Python 的 `split(" ")`（往往会先分配一个 `Vec`/`[]string`/`list`），Rust 用 `split_once` 切片链既简洁又极致高效。
