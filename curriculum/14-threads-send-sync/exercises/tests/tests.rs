use lesson14_exercises::{
    TaskReport, parallel_count_matching, parallel_map_in_place, parallel_sum, run_isolated_tasks,
};

fn assert_send_sync<T: Send + Sync>() {}

#[test]
fn test_parallel_sum() {
    assert_eq!(parallel_sum(&[], 4), 0);
    assert_eq!(parallel_sum(&[42], 0), 42);
    assert_eq!(parallel_sum(&[1, 2, 3], 100), 6);

    let data: Vec<i64> = (1..=10_000).collect();
    let expected: i64 = 10_000 * 10_001 / 2;
    assert_eq!(parallel_sum(&data, 1), expected);
    assert_eq!(parallel_sum(&data, 4), expected);
    assert_eq!(parallel_sum(&data, 7), expected);
}

#[test]
fn test_parallel_map_in_place() {
    let mut empty: Vec<i32> = Vec::new();
    parallel_map_in_place(&mut empty, 4, |x| *x += 1);
    assert!(empty.is_empty());

    let mut nums: Vec<i32> = (0..1_000).collect();
    parallel_map_in_place(&mut nums, 4, |x| *x = *x * 3 + 1);
    let expected: Vec<i32> = (0..1_000).map(|x| x * 3 + 1).collect();
    assert_eq!(nums, expected);

    // 验证非 Copy 类型（String: Send）同样可以无锁并行原地修改
    let mut words = vec![
        String::from("rust"),
        String::from("send"),
        String::from("sync"),
        String::from("scope"),
    ];
    parallel_map_in_place(&mut words, 0, |s| s.make_ascii_uppercase());
    assert_eq!(words, vec!["RUST", "SEND", "SYNC", "SCOPE"]);
}

#[test]
fn test_run_isolated_tasks_handles_panics() {
    assert_send_sync::<TaskReport>();

    let tasks: Vec<Box<dyn FnOnce() -> i32 + Send>> = vec![
        Box::new(|| 10),
        Box::new(|| panic!("boom 1")),
        Box::new(|| 20),
        Box::new(|| 30),
        Box::new(|| panic!("boom 2")),
    ];

    let report = run_isolated_tasks(tasks);
    assert_eq!(
        report,
        TaskReport {
            succeeded: vec![10, 20, 30],
            panicked: 2,
        }
    );

    let empty_tasks: Vec<fn() -> i32> = Vec::new();
    assert_eq!(
        run_isolated_tasks(empty_tasks),
        TaskReport {
            succeeded: Vec::new(),
            panicked: 0,
        }
    );
}

#[test]
fn test_parallel_count_matching() {
    assert_eq!(parallel_count_matching(&[], "rust", 4), 0);

    let lines = vec![
        "rust 2024 is fast",
        "go has goroutines",
        "fearless concurrency in rust",
        "python is dynamic",
        "rust send and sync",
        "cpp smart pointers",
        "scoped threads in rust!",
    ];

    assert_eq!(parallel_count_matching(&lines, "rust", 1), 4);
    assert_eq!(parallel_count_matching(&lines, "rust", 3), 4);
    assert_eq!(parallel_count_matching(&lines, "rust", 99), 4);
    assert_eq!(parallel_count_matching(&lines, "java", 4), 0);
    assert_eq!(parallel_count_matching(&lines, "", 2), lines.len());
}
