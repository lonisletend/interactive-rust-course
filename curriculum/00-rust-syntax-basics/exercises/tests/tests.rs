use lesson00_exercises::{
    format_badge, prefix_sum_4, rect_stats, score, sum_inclusive_evens, unicode_and_byte_len,
};

#[test]
fn test_unicode_and_byte_len() {
    assert_eq!(unicode_and_byte_len("Rust"), (4, 4));
    assert_eq!(unicode_and_byte_len("你好"), (2, 6));
    assert_eq!(unicode_and_byte_len("Rust🦀"), (5, 8));
    assert_eq!(unicode_and_byte_len(""), (0, 0));
}

#[test]
fn test_rect_stats() {
    assert_eq!(rect_stats((4, 5)), (20, 18, false));
    assert_eq!(rect_stats((6, 6)), (36, 24, true));
    assert_eq!(rect_stats((0, 0)), (0, 0, false));
}

#[test]
fn test_prefix_sum_4() {
    assert_eq!(prefix_sum_4([1, 2, 3, 4]), [1, 3, 6, 10]);
    assert_eq!(prefix_sum_4([5, -2, 0, 7]), [5, 3, 3, 10]);
    assert_eq!(prefix_sum_4([0; 4]), [0, 0, 0, 0]);
}

#[test]
fn test_sum_inclusive_evens() {
    assert_eq!(sum_inclusive_evens(2, 6), 12);
    assert_eq!(sum_inclusive_evens(1, 5), 6);
    assert_eq!(sum_inclusive_evens(-4, 2), -4);
    assert_eq!(sum_inclusive_evens(10, 5), 0);
}

#[test]
fn test_module_and_format_badge() {
    assert_eq!(score::clamp_percent(-10), 0);
    assert_eq!(score::clamp_percent(85), 85);
    assert_eq!(score::clamp_percent(150), 100);

    assert_eq!(format_badge("Alice", 85), "[Alice] 85%");
    assert_eq!(format_badge("Bob", 120), "[Bob] 100%");
    assert_eq!(format_badge("Carol", -5), "[Carol] 0%");
}
