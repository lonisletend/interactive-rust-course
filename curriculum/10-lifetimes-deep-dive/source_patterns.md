# 第 10 课真实项目源码精读指南

## 检索目标（用于关联的本地 Rust 仓库）

在关联仓库中定位真实且必要的生命周期标注，体会“什么时候真该写 `'a`”：
1. 零拷贝解析器/词法分析器/视图结构体：`pub struct Foo<'a>`。
2. 高阶 Trait Bound：`for<'a>`（常见于回调接口、Serde `Deserialize` 或解析组合子）。
3. 显式多生命周期或 Rust 2024 `+ use<...>` 精确捕获。

## 推荐 `rg` 检索模式

```bash
rg -n "pub struct \w+<'" --type rust
rg -n "for<'" --type rust
rg -n "\+ use<" --type rust
rg -n ": 'static" --type rust
```

## 黑盒降噪提示

- 如果在结构体上看到 `PhantomData<&'a T>`，先理解为“让编译器知道该类型逻辑上借用了 `'a` 的零大小占位符”，第 23 课讲解底层布局与 Unsafe 时会深入。
- 如果在 serde 代码中看到 `for<'de> Deserialize<'de>`，这是 HRTB 的最经典生态用法，表示“支持从任意短命输入缓冲区反序列化”。

## 兜底赏析片段（未关联仓库或无匹配时使用）

**来源：零拷贝配置切片扫描器（`struct<'a>` + 独立生命周期 + Rust 2024 `+ use<'a>`）**

```rust
pub struct TokenScanner<'a> {
    source: &'a str,
}

impl<'a> TokenScanner<'a> {
    pub fn new(source: &'a str) -> Self {
        Self { source }
    }

    /// 注意：返回 &'a str 而非借用 &self，即使 TokenScanner 临时变量被销毁，切片仍有效
    pub fn first_with_prefix(&self, prefix: &str) -> Option<&'a str> {
        self.source
            .split_whitespace()
            .find(|tok| tok.starts_with(prefix))
    }

    /// Rust 2024 精确捕获：返回迭代器只绑定 source 的 `'a`，不锁住 `exclude`
    pub fn tokens_excluding(
        &self,
        exclude: &str,
    ) -> impl Iterator<Item = &'a str> + use<'a> {
        let excluded = exclude.to_owned();
        self.source
            .split_whitespace()
            .filter(move |tok| *tok != excluded)
    }
}
```

**解读要点**：
- `first_with_prefix(&self, prefix: &str) -> Option<&'a str>` 刻意写明返回 `'a` 而不是省略（省略会绑定 `&self` 生命周期），这样返回的切片直接借自原始 `source`，不受 `TokenScanner` 自身借用范围限制！
- `tokens_excluding` 使用 Rust 2024 的 `+ use<'a>`，既不绑定 `&self` 也不绑定 `exclude`，调用方自由度最大化。
