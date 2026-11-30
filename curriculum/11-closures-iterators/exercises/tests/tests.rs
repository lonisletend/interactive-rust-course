use lesson11_exercises::{
    RangeStep, apply_with_index, parse_positive_csv, run_once_and_tag, sum_even_squares,
};

#[test]
fn test_range_step_iterator() {
    assert!(RangeStep::new(0, 10, 0).is_none());
    assert!(RangeStep::new(0, 10, -2).is_none());

    let vals: Vec<i64> = RangeStep::new(1, 10, 3).expect("valid step").collect();
    assert_eq!(vals, vec![1, 4, 7]);

    let empty: Vec<i64> = RangeStep::new(10, 5, 2).expect("valid step").collect();
    assert!(empty.is_empty());

    // 接近 i64::MAX 时不应溢出 panic
    let near_max: Vec<i64> = RangeStep::new(i64::MAX - 2, i64::MAX, 5)
        .expect("valid step")
        .collect();
    assert_eq!(near_max, vec![i64::MAX - 2]);
}

#[test]
fn test_fn_mut_and_fn_once() {
    let mut running_sum = 0;
    let out = apply_with_index(&[10, 20, 30], |idx, &val| {
        running_sum += val;
        (idx, running_sum)
    });
    assert_eq!(out, vec![(0, 10), (1, 30), (2, 60)]);
    assert_eq!(running_sum, 60);

    let owned = String::from("payload");
    let (tag, len) = run_once_and_tag("upload", move || {
        let consumed = owned;
        consumed.len()
    });
    assert_eq!(tag, "[done] upload");
    assert_eq!(len, 7);
}

#[test]
fn test_sum_even_squares() {
    assert_eq!(sum_even_squares(&[1, 2, 3, 4, 5, 6, 8], 2), 2 * 2 + 4 * 4);
    assert_eq!(sum_even_squares(&[-2, -3, 4], 5), 4 + 16);
    assert_eq!(sum_even_squares(&[1, 3, 5], 3), 0);
    assert_eq!(sum_even_squares(&[2, 4, 6], 0), 0);
}

#[test]
fn test_parse_positive_csv() {
    assert_eq!(
        parse_positive_csv(" 10, , 25,  3 , "),
        Ok(vec![10, 25, 3])
    );
    assert_eq!(parse_positive_csv(" , , "), Ok(Vec::new()));
    assert_eq!(
        parse_positive_csv("1, abc, 3"),
        Err(String::from("invalid number: abc"))
    );
    assert_eq!(
        parse_positive_csv("1, 0, 3"),
        Err(String::from("non-positive number: 0"))
    );
    assert_eq!(
        parse_positive_csv("1, -7, bad"),
        Err(String::from("non-positive number: -7"))
    );
}
