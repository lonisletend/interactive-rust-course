pub fn grade_label(score: i32) -> &'static str {
    if (90..=100).contains(&score) {
        "A"
    } else if (80..=89).contains(&score) {
        "B"
    } else if (70..=79).contains(&score) {
        "C"
    } else if (60..=69).contains(&score) {
        "D"
    } else if (0..=59).contains(&score) {
        "F"
    } else {
        "Invalid"
    }
}

pub fn saturating_sum(nums: &[u32]) -> u32 {
    let mut total: u32 = 0;
    for &n in nums {
        total = total.saturating_add(n);
    }
    total
}

pub fn fibonacci(n: u32) -> u64 {
    if n == 0 {
        return 0;
    }
    let mut prev: u64 = 0;
    let mut curr: u64 = 1;
    let mut step: u32 = 1;
    loop {
        if step == n {
            break curr;
        }
        let next = prev + curr;
        prev = curr;
        curr = next;
        step += 1;
    }
}

pub fn find_first_above(matrix: &[&[i32]], threshold: i32) -> Option<(usize, usize)> {
    for (r, row) in matrix.iter().enumerate() {
        for (c, &val) in row.iter().enumerate() {
            if val > threshold {
                return Some((r, c));
            }
        }
    }
    None
}
