//! 第 09 课练习：泛型、Trait、动态分发与标准库核心 Trait
//!
//! 请实现以下 4 个任务，完成后运行 `verify_exercise.sh 09` 验证。

use std::fmt;
use std::ops::Deref;

// ============================================================================
// 任务 1：定义与实现 dyn-compatible Trait，并通过 `&dyn Summarize` 做异构分发
// ============================================================================

pub trait Summarize {
    fn title(&self) -> &str;

    /// 默认摘要格式：`"[摘要] {title}"`
    fn summary(&self) -> String {
        format!("[摘要] {}", self.title())
    }
}

pub struct Article {
    pub headline: String,
    pub author: String,
}

pub struct Note {
    pub title: String,
}

impl Summarize for Article {
    /// 返回文章标题 `headline`
    fn title(&self) -> &str {
        todo!("返回 Article 的 headline 切片")
    }

    /// 覆盖默认实现，返回 `"《{headline}》- {author}"`
    fn summary(&self) -> String {
        todo!("返回格式化的文章摘要")
    }
}

impl Summarize for Note {
    /// 返回笔记标题 `title`（`summary` 直接复用 Trait 默认实现即可）
    fn title(&self) -> &str {
        todo!("返回 Note 的 title 切片")
    }
}

/// 接收异构的 `&[&dyn Summarize]`，依次调用 `.summary()` 收集为 `Vec<String>`
pub fn render_all(items: &[&dyn Summarize]) -> Vec<String> {
    let _ = items;
    todo!("遍历 &dyn Summarize 切片并收集每个元素的 summary()")
}

// ============================================================================
// 任务 2：泛型函数 + Trait Bound（单态化静态分发）
// ============================================================================

/// 返回切片 `items` 中最大的前 `k` 个元素（按降序排列）。
///
/// 规则：
/// - 若 `k == 0` 或 `items` 为空，返回空 `Vec`；
/// - 若 `k >= items.len()`，返回全部元素的降序副本。
pub fn top_k<T: Ord + Clone>(items: &[T], k: usize) -> Vec<T> {
    let _ = (items, k);
    todo!("克隆并排序，返回最大的前 k 个元素（降序）")
}

// ============================================================================
// 任务 3：标准库 `Display` 与 `From` Trait
// ============================================================================

#[derive(Debug, Clone, PartialEq)]
pub struct Metric {
    pub name: String,
    pub value: f64,
    pub unit: String,
}

/// 实现 `Display`，输出格式为 `"{name}: {value:.2} {unit}"`（数值保留 2 位小数）
impl fmt::Display for Metric {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let _ = f;
        todo!("格式化输出 name: value(.2) unit")
    }
}

/// 实现 `From<(&str, f64, &str)>`，从而自动获得 `Into<Metric>`
impl From<(&str, f64, &str)> for Metric {
    fn from(value: (&str, f64, &str)) -> Self {
        let _ = value;
        todo!("将 (name, value, unit) 三元组转换为 Metric")
    }
}

// ============================================================================
// 任务 4：`AsRef<str>` 泛化参数 + Newtype 的 `TryFrom` 与 `Deref`
// ============================================================================

/// 统计 `items` 中以 `prefix` 开头的元素个数。
/// 利用 `AsRef<str>`，调用方可同时传入 `&[&str]`、`&[String]` 等不同字符串切片。
pub fn count_matching_prefix<S: AsRef<str>>(items: &[S], prefix: impl AsRef<str>) -> usize {
    let _ = (items, prefix);
    todo!("统计 items 中以 prefix 开头的元素数量")
}

/// 非空标签 Newtype（内部保存 trim 后的非空字符串）
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NonEmptyTag(String);

/// 若输入 `raw.trim()` 为空，返回 `Err("tag cannot be empty")`；
/// 否则保存 trim 后的字符串并返回 `Ok(NonEmptyTag(...))`。
impl TryFrom<&str> for NonEmptyTag {
    type Error = &'static str;

    fn try_from(raw: &str) -> Result<Self, Self::Error> {
        let _ = raw;
        todo!("校验并构造 NonEmptyTag")
    }
}

/// 实现 `Deref<Target = str>`，使 `&NonEmptyTag` 可自动强制转换为 `&str`
impl Deref for NonEmptyTag {
    type Target = str;

    fn deref(&self) -> &Self::Target {
        todo!("返回内部字符串的 &str 借用")
    }
}
