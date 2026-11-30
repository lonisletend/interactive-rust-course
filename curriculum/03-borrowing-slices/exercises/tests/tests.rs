use lesson03_exercises::{
    clamp_in_place, longest_positive_run, reverse_in_place, split_key_value,
};

#[test]
fn test_clamp_in_place() {
    let mut nums = [3, 10, 5, 12, 8];
    let changed = clamp_in_place(&mut nums, 8);
    assert_eq!(changed, 2);
    assert_eq!(nums, [3, 8, 5, 8, 8]);

    let mut empty: [i32; 0] = [];
    assert_eq!(clamp_in_place(&mut empty, 5), 0);
}

#[test]
fn test_split_key_value() {
    assert_eq!(split_key_value("host = 127.0.0.1"), Some(("host", "127.0.0.1")));
    assert_eq!(split_key_value("  token = a=b=c  "), Some(("token", "a=b=c")));
    assert_eq!(split_key_value("empty_val="), Some(("empty_val", "")));
    assert_eq!(split_key_value("=no_key"), None);
    assert_eq!(split_key_value("   =no_key"), None);
    assert_eq!(split_key_value("no_equals_sign"), None);
}

#[test]
fn test_reverse_in_place() {
    let mut a = [1, 2, 3, 4, 5];
    reverse_in_place(&mut a);
    assert_eq!(a, [5, 4, 3, 2, 1]);

    let mut b = vec!["rust", "go"];
    reverse_in_place(&mut b);
    assert_eq!(b, vec!["go", "rust"]);

    let mut empty: [i32; 0] = [];
    reverse_in_place(&mut empty);
    assert_eq!(empty, []);
}

#[test]
fn test_longest_positive_run() {
    assert_eq!(longest_positive_run(&[1, 2, 0, 3, 4, 5, -1, 2]), 3);
    assert_eq!(longest_positive_run(&[-1, 0, -5]), 0);
    assert_eq!(longest_positive_run(&[]), 0);
    assert_eq!(longest_positive_run(&[7, 8, 9]), 3);
}
