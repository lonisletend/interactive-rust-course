//! 第 12 课练习：单元测试、集成测试、Doctest、`#[should_panic]` 与 Feature 条件编译
//!
//! 本 crate 在 `Cargo.toml` 中定义了可选特性 `strict`：
//! - 默认测试：`cargo test`
//! - 严格模式测试：`cargo test --features strict`
//!
//! 请实现以下 4 个任务，完成后运行 `verify_exercise.sh 12` 验证。

/// 任务 1：支持 Cargo Feature `strict` 条件编译的用户名校验器（含 Doctest！）
///
/// 规则（默认模式）：
/// - 按字符数（`chars().count()`）长度必须在 `3..=20` 之间，否则返回 `Err`；
/// - 每个字符必须是 ASCII 字母、数字、`'_'` 或 `'-'`，否则返回 `Err`；
/// - 全部满足时返回 `Ok(name)`。
///
/// 额外规则（仅在启用 `feature = "strict"` 时生效，体现 Feature 可加性）：
/// - 首字符必须是 ASCII 字母（`is_ascii_alphabetic()`），否则返回 `Err`；
/// - 不能包含连续两个连字符 `"--"`，否则返回 `Err`。
///
/// # Examples
///
/// ```
/// use lesson12_exercises::validate_username;
///
/// assert_eq!(validate_username("rust_dev2024"), Ok("rust_dev2024"));
/// assert!(validate_username("ab").is_err());
/// assert!(validate_username("bad name!").is_err());
/// ```
pub fn validate_username(name: &str) -> Result<&str, String> {
    let _ = name;
    todo!("实现默认规则，并在 cfg!(feature = \"strict\") 下追加严格规则")
}

/// 任务 2：触发明确错误信息的 panic（用于 `#[should_panic(expected = "...")]` 测试）
///
/// 规则：
/// - 若 `b == 0`，必须以包含 `"divisor must not be zero"` 的消息触发 `panic!`；
/// - 否则返回 `a / b`（为防 `i64::MIN / -1` 溢出，可使用 `checked_div` 并在溢出时 panic）。
pub fn divide_checked_or_panic(a: i64, b: i64) -> i64 {
    let _ = (a, b);
    todo!("b == 0 时 panic!(\"divisor must not be zero\")，否则安全计算 a / b")
}

/// 任务 3：将文章标题规范化为 URL Slug（含 Doctest 与 Result 集成测试）
///
/// 规则：
/// - 将所有 ASCII 字母转为小写；
/// - 保留 ASCII 字母与数字；其他所有字符视为分隔符，并将连续分隔符折叠为单个 `'-'`；
/// - 去除首尾多余的 `'-'`；
/// - 若最终结果为空字符串，返回 `Err(String::from("empty slug"))`。
///
/// # Examples
///
/// ```
/// use lesson12_exercises::to_slug;
///
/// assert_eq!(to_slug("Hello, Rust 2024!"), Ok(String::from("hello-rust-2024")));
/// assert!(to_slug("!!!").is_err());
/// ```
pub fn to_slug(title: &str) -> Result<String, String> {
    let _ = title;
    todo!("实现 URL slug 规范化，结果为空时返回 Err(\"empty slug\")")
}

/// 任务 4：返回当前编译配置所激活的校验档位名称
///
/// 规则：
/// - 启用 `feature = "strict"` 时返回 `"strict"`；
/// - 否则返回 `"standard"`。
pub fn active_profile_label() -> &'static str {
    todo!("使用 cfg!(feature = \"strict\") 或 #[cfg(...)] 返回当前模式名称")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_smoke_test() {
        assert_eq!(to_slug("Unit Test"), Ok(String::from("unit-test")));
    }
}
