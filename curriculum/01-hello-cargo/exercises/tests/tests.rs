use lesson01_exercises::{fibonacci, find_first_above, grade_label, saturating_sum};

#[test]
fn test_grade_label() {
    assert_eq!(grade_label(100), "A");
    assert_eq!(grade_label(90), "A");
    assert_eq!(grade_label(85), "B");
    assert_eq!(grade_label(70), "C");
    assert_eq!(grade_label(60), "D");
    assert_eq!(grade_label(0), "F");
    assert_eq!(grade_label(-1), "Invalid");
    assert_eq!(grade_label(101), "Invalid");
}

#[test]
fn test_saturating_sum() {
    assert_eq!(saturating_sum(&[]), 0);
    assert_eq!(saturating_sum(&[1, 2, 3, 4]), 10);
    assert_eq!(saturating_sum(&[u32::MAX - 5, 10, 20]), u32::MAX);
}

#[test]
fn test_fibonacci() {
    assert_eq!(fibonacci(0), 0);
    assert_eq!(fibonacci(1), 1);
    assert_eq!(fibonacci(2), 1);
    assert_eq!(fibonacci(10), 55);
    assert_eq!(fibonacci(50), 12_586_269_025);
}

#[test]
fn test_find_first_above() {
    let r0: &[i32] = &[1, 2, 3];
    let r1: &[i32] = &[4, 10, 6];
    let r2: &[i32] = &[7, 8, 20];
    let matrix = [r0, r1, r2];

    assert_eq!(find_first_above(&matrix, 5), Some((1, 1)));
    assert_eq!(find_first_above(&matrix, 10), Some((2, 2)));
    assert_eq!(find_first_above(&matrix, 100), None);
    assert_eq!(find_first_above(&[], 0), None);
}
