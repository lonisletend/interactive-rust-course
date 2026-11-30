use lesson09_exercises::{
    Article, Metric, NonEmptyTag, Note, Summarize, count_matching_prefix, render_all, top_k,
};

#[test]
fn test_summarize_dynamic_dispatch() {
    let article = Article {
        headline: String::from("Rust 2024 发布"),
        author: String::from("Alice"),
    };
    let note = Note {
        title: String::from("Trait 笔记"),
    };

    let items: Vec<&dyn Summarize> = vec![&article, &note];
    assert_eq!(
        render_all(&items),
        vec![
            String::from("《Rust 2024 发布》- Alice"),
            String::from("[摘要] Trait 笔记"),
        ]
    );
}

#[test]
fn test_top_k_generics() {
    assert_eq!(top_k(&[3, 1, 9, 4, 9, 2], 3), vec![9, 9, 4]);
    assert_eq!(top_k(&["rust", "go", "zig", "c"], 2), vec!["zig", "rust"]);
    assert_eq!(top_k(&[5, 1], 10), vec![5, 1]);
    assert_eq!(top_k(&[1, 2, 3], 0), Vec::<i32>::new());
    assert_eq!(top_k::<i32>(&[], 3), Vec::<i32>::new());
}

#[test]
fn test_metric_display_and_from() {
    let m: Metric = ("latency", 12.3456, "ms").into();
    assert_eq!(m.name, "latency");
    assert_eq!(m.unit, "ms");
    assert_eq!(m.to_string(), "latency: 12.35 ms");

    let m2 = Metric::from(("cpu", 80.0, "%"));
    assert_eq!(format!("{m2}"), "cpu: 80.00 %");
}

#[test]
fn test_as_ref_and_non_empty_tag_deref() {
    let str_slice = ["api/v1", "api/v2", "web/home"];
    assert_eq!(count_matching_prefix(&str_slice, "api/"), 2);

    let string_vec = vec![
        String::from("RUST_LOG"),
        String::from("RUST_BACKTRACE"),
        String::from("PATH"),
    ];
    let prefix = String::from("RUST_");
    assert_eq!(count_matching_prefix(&string_vec, &prefix), 2);

    assert_eq!(NonEmptyTag::try_from("   "), Err("tag cannot be empty"));
    let tag = NonEmptyTag::try_from("  backend  ").expect("valid tag");
    // 利用 Deref<Target = str> 自动解引用调用 &str 方法及传入接受 &str 的函数
    assert_eq!(tag.len(), 7);
    assert!(tag.starts_with("back"));
    let as_str: &str = &tag;
    assert_eq!(as_str, "backend");
}
