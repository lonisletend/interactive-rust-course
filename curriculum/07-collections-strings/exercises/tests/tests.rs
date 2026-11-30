use std::path::PathBuf;

use lesson07_exercises::{
    group_by_extension, merge_sorted_dedup, safe_truncate, word_frequency,
};

#[test]
fn test_word_frequency() {
    let text = "Rust, rust! Is RUST fast? Yes (very fast)...   ";
    let freq = word_frequency(text);
    assert_eq!(freq.get("rust"), Some(&3));
    assert_eq!(freq.get("is"), Some(&1));
    assert_eq!(freq.get("fast"), Some(&2));
    assert_eq!(freq.get("yes"), Some(&1));
    assert_eq!(freq.get("very"), Some(&1));
    assert_eq!(freq.len(), 5);

    assert!(word_frequency("  ... !!! ()  ").is_empty());
}

#[test]
fn test_safe_truncate_utf8() {
    let s = "Hello, 世界🦀Rust!";
    assert_eq!(safe_truncate(s, 0), "");
    assert_eq!(safe_truncate(s, 5), "Hello");
    assert_eq!(safe_truncate(s, 9), "Hello, 世界");
    assert_eq!(safe_truncate(s, 10), "Hello, 世界🦀");
    assert_eq!(safe_truncate(s, 100), s);
    assert_eq!(safe_truncate("", 5), "");
}

#[test]
fn test_group_by_extension() {
    let paths = vec![
        PathBuf::from("src/main.rs"),
        PathBuf::from("src/LIB.RS"),
        PathBuf::from("README.md"),
        PathBuf::from("Makefile"),
        PathBuf::from("docs/guide.MD"),
        PathBuf::from(".gitignore"),
    ];
    let grouped = group_by_extension(&paths);

    assert_eq!(
        grouped.get("rs"),
        Some(&vec![
            PathBuf::from("src/main.rs"),
            PathBuf::from("src/LIB.RS"),
        ])
    );
    assert_eq!(
        grouped.get("md"),
        Some(&vec![
            PathBuf::from("README.md"),
            PathBuf::from("docs/guide.MD"),
        ])
    );
    assert_eq!(
        grouped.get("<none>"),
        Some(&vec![
            PathBuf::from("Makefile"),
            PathBuf::from(".gitignore"),
        ])
    );
    assert_eq!(grouped.len(), 3);
}

#[test]
fn test_merge_sorted_dedup() {
    assert_eq!(
        merge_sorted_dedup(&[1, 2, 2, 5, 9], &[2, 3, 5, 5, 10]),
        vec![1, 2, 3, 5, 9, 10]
    );
    assert_eq!(merge_sorted_dedup(&[], &[1, 1, 2]), vec![1, 2]);
    assert_eq!(merge_sorted_dedup(&[-5, -5, 0], &[]), vec![-5, 0]);
    assert_eq!(merge_sorted_dedup(&[], &[]), Vec::<i32>::new());
}
