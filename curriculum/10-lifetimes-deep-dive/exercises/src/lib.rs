//! 第 10 课练习：显式生命周期、独立生命周期、HRTB 与 Rust 2024 精确捕获
//!
//! 请实现以下 4 个任务，完成后运行 `verify_exercise.sh 10` 验证。

/// 任务 1：多引用参数的显式生命周期
///
/// 规则：
/// - 若 `a` 和 `b` 都为空字符串，返回 `default`；
/// - 否则返回 `a` 与 `b` 中 Unicode 字符数（`chars().count()`）更长者；
/// - 字符数相同时返回 `a`。
pub fn longest_or_default<'a>(a: &'a str, b: &'a str, default: &'a str) -> &'a str {
    let _ = (a, b, default);
    todo!("比较 a、b 的字符数，均为空时返回 default")
}

/// 任务 2：结构体持有引用 + 独立生命周期（避免过度约束）
#[derive(Debug, PartialEq, Eq)]
pub struct KeyValue<'a> {
    pub key: &'a str,
    pub value: &'a str,
}

/// 零拷贝解析单行 `"key: value"`：
/// - 按第一个 `':'` 拆分并对左右两侧 `trim()`；
/// - 若不含 `':'` 或 `key` 为空，返回 `None`；
/// - 否则返回 `Some(KeyValue { key, value })`，全程借用 `line` 不分配堆内存。
pub fn parse_header(line: &str) -> Option<KeyValue<'_>> {
    let _ = line;
    todo!("零拷贝解析 key: value 为 KeyValue<'_>")
}

/// 独立生命周期示例：
/// 当 `kv.key` 以 `expected_prefix` 开头时返回 `Some(kv.key)`，否则返回 `None`。
/// 注意返回值生命周期为 `'a`，与 `expected_prefix` 的匿名生命周期完全独立！
pub fn key_if_matches<'a>(kv: &KeyValue<'a>, expected_prefix: &str) -> Option<&'a str> {
    let _ = (kv, expected_prefix);
    todo!("前缀匹配时返回 Some(kv.key)")
}

/// 任务 3：高阶 Trait Bound（HRTB：`for<'a>`）
///
/// 规则：
/// - 先在函数内部构造局部字符串：`let normalized = input.trim().to_lowercase();`；
/// - 将 `&normalized` 传入闭包 `f`，再将 `f` 返回的切片转为 `String` 返回。
pub fn apply_to_normalized<F>(input: &str, f: F) -> String
where
    F: for<'a> Fn(&'a str) -> &'a str,
{
    let _ = (input, f);
    todo!("构造局部 normalized 字符串并调用 HRTB 闭包 f")
}

/// 任务 4：Rust 2024 `+ use<'a>` 精确捕获（Precise Capturing）
///
/// 规则：
/// - 返回一个惰性迭代器，产出 `text` 中所有包含子串 `needle` 的行（`&'a str`）；
/// - 由于返回类型标注了 `+ use<'a>`，迭代器只能借用 `text`，不能借用 `needle`；
/// - 提示：把 `needle` 转为拥有所有权的 `String` 并 `move` 进 `filter` 闭包！
pub fn lines_matching<'a>(
    text: &'a str,
    needle: &str,
) -> impl Iterator<Item = &'a str> + use<'a> {
    let _ = (text, needle);
    #[allow(unreachable_code)]
    {
        todo!("使用 owned needle + move 闭包实现不捕获 needle 生命周期的过滤迭代器");
        std::iter::empty()
    }
}
