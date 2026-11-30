//! 第 12 课参考实现

/// 支持 Cargo Feature `strict` 条件编译的用户名校验器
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
    let char_len = name.chars().count();
    if !(3..=20).contains(&char_len) {
        return Err(format!("username length {char_len} out of range 3..=20"));
    }

    if !name
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    {
        return Err(String::from("username contains invalid characters"));
    }

    if cfg!(feature = "strict") {
        let starts_with_letter = name
            .as_bytes()
            .first()
            .is_some_and(u8::is_ascii_alphabetic);
        if !starts_with_letter {
            return Err(String::from(
                "strict mode requires username to start with an ASCII letter",
            ));
        }
        if name.contains("--") {
            return Err(String::from(
                "strict mode forbids consecutive hyphens '--'",
            ));
        }
    }

    Ok(name)
}

pub fn divide_checked_or_panic(a: i64, b: i64) -> i64 {
    assert!(b != 0, "divisor must not be zero");
    a.checked_div(b).expect("integer division overflow")
}

/// 将文章标题规范化为 URL Slug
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
    let mut out = String::with_capacity(title.len());
    let mut prev_was_dash = true;

    for ch in title.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            prev_was_dash = false;
        } else if !prev_was_dash {
            out.push('-');
            prev_was_dash = true;
        }
    }

    if out.ends_with('-') {
        out.pop();
    }

    if out.is_empty() {
        return Err(String::from("empty slug"));
    }

    Ok(out)
}

pub fn active_profile_label() -> &'static str {
    if cfg!(feature = "strict") {
        "strict"
    } else {
        "standard"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_smoke_test() {
        assert_eq!(to_slug("Unit Test"), Ok(String::from("unit-test")));
    }

    #[test]
    fn unit_profile_matches_cfg() {
        if cfg!(feature = "strict") {
            assert_eq!(active_profile_label(), "strict");
        } else {
            assert_eq!(active_profile_label(), "standard");
        }
    }
}
