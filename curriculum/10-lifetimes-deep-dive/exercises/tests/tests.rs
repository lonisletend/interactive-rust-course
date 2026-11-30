use lesson10_exercises::{
    KeyValue, apply_to_normalized, key_if_matches, lines_matching, longest_or_default,
    parse_header,
};

#[test]
fn test_longest_or_default() {
    assert_eq!(longest_or_default("rust", "go", "fallback"), "rust");
    assert_eq!(longest_or_default("hi", "世界你好", "fallback"), "世界你好");
    assert_eq!(longest_or_default("abc", "xyz", "fallback"), "abc");
    assert_eq!(longest_or_default("", "", "fallback"), "fallback");
}

#[test]
fn test_key_value_and_independent_lifetime() {
    let raw = String::from("  X-Request-Id :  abc-123  ");
    let kv = parse_header(&raw).expect("valid header");
    assert_eq!(
        kv,
        KeyValue {
            key: "X-Request-Id",
            value: "abc-123",
        }
    );
    assert_eq!(parse_header("no-colon"), None);
    assert_eq!(parse_header("  : value"), None);

    // 验证独立生命周期：临时 prefix 提前销毁，返回值 matched_key 仍合法存活
    let matched_key = {
        let temp_prefix = String::from("X-Req");
        key_if_matches(&kv, &temp_prefix)
    };
    assert_eq!(matched_key, Some("X-Request-Id"));
}

#[test]
fn test_apply_to_normalized_hrtb() {
    let out = apply_to_normalized("  Hello, RUST World!  ", |s| {
        s.split(',').nth(1).map(str::trim).unwrap_or(s)
    });
    assert_eq!(out, "rust world!");

    let prefix = apply_to_normalized("  FOO:BAR  ", |s| s.split(':').next().unwrap_or(""));
    assert_eq!(prefix, "foo");
}

#[test]
fn test_lines_matching_rust_2024_precise_capturing() {
    let text = "ERROR: disk full\nINFO: started\nERROR: timeout\nDEBUG: ping";

    // 关键验证：needle 在内层作用域结束后立即被 drop，
    // 但由于返回值标注了 `+ use<'a>`，iter 依然可以在外层合法迭代！
    let iter = {
        let ephemeral_needle = String::from("ERROR");
        lines_matching(text, &ephemeral_needle)
    };

    let matched: Vec<&str> = iter.collect();
    assert_eq!(matched, vec!["ERROR: disk full", "ERROR: timeout"]);
}
