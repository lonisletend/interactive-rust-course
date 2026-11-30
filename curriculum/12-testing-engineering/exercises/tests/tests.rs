use lesson12_exercises::{
    active_profile_label, divide_checked_or_panic, to_slug, validate_username,
};

#[test]
fn test_validate_username_standard_rules() {
    assert_eq!(validate_username("alice_01"), Ok("alice_01"));
    assert_eq!(validate_username("rust-2024"), Ok("rust-2024"));

    // 长度边界
    assert!(validate_username("").is_err());
    assert!(validate_username("ab").is_err());
    assert!(validate_username("a_very_long_username_123").is_err());

    // 非法字符
    assert!(validate_username("rust dev").is_err());
    assert!(validate_username("user@host").is_err());
}

#[cfg(not(feature = "strict"))]
#[test]
fn test_default_feature_allows_non_strict_usernames() {
    assert_eq!(active_profile_label(), "standard");
    assert_eq!(validate_username("123user"), Ok("123user"));
    assert_eq!(validate_username("foo--bar"), Ok("foo--bar"));
}

#[cfg(feature = "strict")]
#[test]
fn test_strict_feature_enforces_extra_rules() {
    assert_eq!(active_profile_label(), "strict");
    assert_eq!(validate_username("alice-bob_1"), Ok("alice-bob_1"));
    assert!(validate_username("123user").is_err());
    assert!(validate_username("foo--bar").is_err());
}

#[test]
fn test_divide_normal() {
    assert_eq!(divide_checked_or_panic(42, 6), 7);
    assert_eq!(divide_checked_or_panic(-15, 4), -3);
}

#[test]
#[should_panic(expected = "divisor must not be zero")]
fn test_divide_panics_with_expected_message() {
    divide_checked_or_panic(10, 0);
}

#[test]
fn test_to_slug_with_result_return() -> Result<(), String> {
    assert_eq!(to_slug("  Rust 2024: Zero-Cost!  ")?, "rust-2024-zero-cost");
    assert_eq!(to_slug("a___b---c   d")?, "a-b-c-d");
    assert_eq!(to_slug("Rust")?, "rust");
    assert_eq!(to_slug("   ---   "), Err(String::from("empty slug")));
    Ok(())
}
