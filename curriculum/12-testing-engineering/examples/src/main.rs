mod parser {
    /// `pub(crate)` 仅对当前 crate 可见，避免把内部辅助逻辑泄漏到外部公共 API
    pub(crate) fn parse_positive_port(raw: &str) -> Result<u16, String> {
        let port: u16 = raw
            .trim()
            .parse()
            .map_err(|_| format!("invalid port: {raw}"))?;
        if !is_nonzero_port(port) {
            return Err(String::from("port must be non-zero"));
        }
        Ok(port)
    }

    fn is_nonzero_port(port: u16) -> bool {
        port > 0
    }

    // 单元测试与源码同处一模块，可直接测试私有函数 `is_nonzero_port`
    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn test_private_helper() {
            assert!(!is_nonzero_port(0));
            assert!(is_nonzero_port(8080));
        }

        #[test]
        fn test_parse_port_returns_result() -> Result<(), String> {
            let port = parse_positive_port(" 8080 ")?;
            assert_eq!(port, 8080);
            assert!(parse_positive_port("0").is_err());
            Ok(())
        }
    }
}

fn require_non_empty(s: &str) -> &str {
    assert!(!s.trim().is_empty(), "input must not be empty");
    s.trim()
}

#[cfg(feature = "verbose")]
fn extra_diagnostics() {
    println!("[verbose] 仅在启用 `--features verbose` 时才会被编译进二进制！");
}

fn main() {
    println!("--- 1. 条件编译 cfg! 与 #[cfg(feature = ...)] ---");
    println!("当前是否启用 verbose 特性: {}", cfg!(feature = "verbose"));

    #[cfg(feature = "verbose")]
    extra_diagnostics();

    #[cfg(not(feature = "verbose"))]
    println!("提示：可尝试加上 `--features verbose` 再次运行观察条件编译分支！");

    println!("\n--- 2. 模块可见性 pub(crate) ---");
    let port = parser::parse_positive_port(" 9090 ").expect("valid port");
    println!("解析端口成功: {port}");

    // [反例 1] 取消注释观察 E0603（无法在模块外部访问私有函数）:
    // let _ = parser::is_nonzero_port(8080);

    println!("\n--- 3. 运行内置测试 ---");
    println!("require_non_empty = {:?}", require_non_empty("  rust  "));
    println!("请运行 `cargo test --manifest-path curriculum/12-testing-engineering/examples/Cargo.toml` 执行单元测试！");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[should_panic(expected = "input must not be empty")]
    fn test_require_non_empty_panics() {
        require_non_empty("   ");
    }
}
